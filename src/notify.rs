//! Системные уведомления: одно на ключ, новое заменяет прежнее, нажатие
//! открывает чат, а открытый чат своё уведомление убирает.
//!
//! Говорим со службой `org.freedesktop.Notifications` через `gdbus` (пакет
//! glib), как и с экранной клавиатурой: D-Bus-библиотеку ради трёх методов
//! тянуть незачем. Нет `gdbus` или службы — уведомлений просто нет.
//!
//! Что сказать и говорить ли вообще, решают модели (см. `ChatListModel`):
//! здесь только показ.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Notifier = super::NotifierRust;

        /// По уведомлению нажали: открыть этот чат.
        #[qsignal]
        fn opened(self: Pin<&mut Notifier>, chat_id: QString);

        /// Показывает уведомление; прежнее с тем же ключом заменяется.
        #[qinvokable]
        fn show(self: &Notifier, key: &QString, chat_id: &QString, title: &QString, body: &QString);

        /// Убирает уведомление с этим ключом, если оно ещё висит.
        #[qinvokable]
        fn dismiss(self: &Notifier, key: &QString);

        /// Убирает все уведомления: выход из аккаунта.
        #[qinvokable]
        #[cxx_name = "dismissAll"]
        fn dismiss_all(self: &Notifier);
    }

    impl cxx_qt::Threading for Notifier {}
    impl cxx_qt::Initialize for Notifier {}
}

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};

use cxx_qt::Threading;
use cxx_qt_lib::QString;

use crate::account;

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

enum Order {
    Show { key: String, chat_id: String, title: String, body: String },
    Dismiss { key: String },
    DismissAll,
}

/// Висящие уведомления: по ключу — номер у службы и чат, который открыть.
type Shown = Arc<Mutex<HashMap<String, (u32, String)>>>;

#[derive(Default)]
pub struct NotifierRust {
    orders: Option<Sender<Order>>,
}

/// Слушатель нажатий — отдельный процесс `gdbus monitor`; его надо
/// остановить при выходе, иначе он переживёт приложение.
static MONITOR: Mutex<Option<Child>> = Mutex::new(None);

pub fn shutdown() {
    if let Some(mut monitor) = MONITOR.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take() {
        let _ = monitor.kill();
        let _ = monitor.wait();
    }
}

/// Строка в записи GVariant: в кавычках, с экранированием. Без этого
/// `gdbus` разбирал бы заголовок вида `'x'` или `[1]` как значение,
/// а не как текст.
fn gvariant_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Тело уведомления служба читает как разметку: чужой текст экранируется,
/// иначе `<b>` из сообщения стал бы жирным, а `<a href>` — ссылкой.
fn escape_markup(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Номер из ответа `Notify`: `(uint32 42,)`.
fn parse_id(answer: &str) -> Option<u32> {
    answer.split("uint32").nth(1)?.trim().trim_end_matches([',', ')']).trim().parse().ok()
}

/// Сигнал из вывода `gdbus monitor`: имя и номер уведомления.
/// Строка вида `/org/…: org.freedesktop.Notifications.ActionInvoked (uint32 42, 'default')`.
fn parse_signal(line: &str) -> Option<(&str, u32)> {
    let (_, rest) = line.split_once("org.freedesktop.Notifications.")?;
    let (name, args) = rest.split_once(' ')?;
    let id = args.split("uint32").nth(1)?.trim_start();
    let digits: String = id.chars().take_while(char::is_ascii_digit).collect();
    Some((name, digits.parse().ok()?))
}

fn gdbus(method: &str, args: &[String]) -> Option<String> {
    let output = Command::new("gdbus")
        .args(["call", "--session", "--dest", SERVICE, "--object-path", PATH, "--method"])
        .arg(format!("{SERVICE}.{method}"))
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Значок приложения файлом: служба уведомлений берёт его по пути.
fn icon_path() -> String {
    static ICON: &[u8] = include_bytes!("../assets/icon.png");
    let path = account::root().join("cache").join("icon.png");
    if !path.exists() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&path, ICON);
    }
    path.to_string_lossy().into_owned()
}

fn close(id: u32) {
    let _ = gdbus("CloseNotification", &[format!("uint32 {id}")]);
}

/// Исполняет заказы по одному: порядок показа и снятия сохраняется,
/// а окно `gdbus` не ждёт.
fn serve(orders: std::sync::mpsc::Receiver<Order>, shown: Shown) {
    let icon = icon_path();
    for order in orders {
        match order {
            Order::Show { key, chat_id, title, body } => {
                let replaces = shown.lock().ok().and_then(|shown| shown.get(&key).map(|(id, _)| *id)).unwrap_or(0);
                let answer = gdbus(
                    "Notify",
                    &[
                        gvariant_string("Ratatosk"),
                        format!("uint32 {replaces}"),
                        gvariant_string(&icon),
                        gvariant_string(&title),
                        gvariant_string(&escape_markup(&body)),
                        // «default» — нажатие по самому уведомлению.
                        format!("[{}, {}]", gvariant_string("default"), gvariant_string("Открыть")),
                        "{'category': <'im.received'>}".to_owned(),
                        "int32 -1".to_owned(),
                    ],
                );
                if let (Some(id), Ok(mut shown)) = (answer.as_deref().and_then(parse_id), shown.lock()) {
                    shown.insert(key, (id, chat_id));
                }
            }
            Order::Dismiss { key } => {
                let id = shown.lock().ok().and_then(|mut shown| shown.remove(&key)).map(|(id, _)| id);
                if let Some(id) = id {
                    close(id);
                }
            }
            Order::DismissAll => {
                let ids: Vec<u32> = shown
                    .lock()
                    .map(|mut shown| shown.drain().map(|(_, (id, _))| id).collect())
                    .unwrap_or_default();
                ids.into_iter().for_each(close);
            }
        }
    }
}

impl cxx_qt::Initialize for qobject::Notifier {
    fn initialize(mut self: Pin<&mut Self>) {
        use cxx_qt::CxxQtType;

        let shown: Shown = Arc::default();
        let (sender, orders) = channel();
        let for_worker = Arc::clone(&shown);
        if std::thread::Builder::new().name("notify".into()).spawn(move || serve(orders, for_worker)).is_err() {
            return;
        }
        self.as_mut().rust_mut().orders = Some(sender);

        // Нажатия и закрытия приходят сигналами службы.
        let monitor = Command::new("gdbus")
            .args(["monitor", "--session", "--dest", SERVICE, "--object-path", PATH])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut monitor) = monitor else { return };
        let Some(output) = monitor.stdout.take() else { return };
        *MONITOR.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(monitor);
        let qt_thread = self.qt_thread();
        let _ = std::thread::Builder::new().name("notify-clicks".into()).spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                let Some((signal, id)) = parse_signal(&line) else { continue };
                let Ok(mut shown) = shown.lock() else { break };
                let Some(key) = shown.iter().find(|(_, (shown_id, _))| *shown_id == id).map(|(key, _)| key.clone())
                else {
                    // Чужое уведомление: служба одна на всех.
                    continue;
                };
                match signal {
                    "ActionInvoked" => {
                        let chat_id = shown.get(&key).map(|(_, chat_id)| chat_id.clone()).unwrap_or_default();
                        drop(shown);
                        if qt_thread.queue(move |notifier| notifier.opened(QString::from(&chat_id))).is_err() {
                            break;
                        }
                    }
                    "NotificationClosed" => {
                        shown.remove(&key);
                    }
                    _ => {}
                }
            }
        });
    }
}

impl qobject::Notifier {
    fn order(&self, order: Order) {
        if let Some(orders) = &self.orders {
            let _ = orders.send(order);
        }
    }

    pub fn show(&self, key: &QString, chat_id: &QString, title: &QString, body: &QString) {
        self.order(Order::Show {
            key: key.to_string(),
            chat_id: chat_id.to_string(),
            title: title.to_string(),
            body: body.to_string(),
        });
    }

    pub fn dismiss(&self, key: &QString) {
        self.order(Order::Dismiss { key: key.to_string() });
    }

    pub fn dismiss_all(&self) {
        self.order(Order::DismissAll);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_cannot_be_read_as_gvariant_values() {
        assert_eq!(gvariant_string("просто"), "\"просто\"");
        assert_eq!(gvariant_string("he said \"hi\""), "\"he said \\\"hi\\\"\"");
        assert_eq!(gvariant_string("a\\b"), "\"a\\\\b\"");
        assert_eq!(gvariant_string("раз\nдва\tтри\r"), "\"раз\\nдва три\"");
        assert_eq!(gvariant_string("['x', <1>]"), "\"['x', <1>]\"");
        assert_eq!(gvariant_string("a\u{0}b\u{7}"), "\"ab\"");
    }

    #[test]
    fn body_markup_from_a_message_is_escaped() {
        assert_eq!(escape_markup("<b>жирно</b> & <a href=\"x\">y</a>"), "&lt;b&gt;жирно&lt;/b&gt; &amp; &lt;a href=\"x\"&gt;y&lt;/a&gt;");
    }

    #[test]
    fn service_answers_are_parsed() {
        assert_eq!(parse_id("(uint32 42,)\n"), Some(42));
        assert_eq!(parse_id("()"), None);
        let clicked = "/org/freedesktop/Notifications: org.freedesktop.Notifications.ActionInvoked (uint32 7, 'default')";
        assert_eq!(parse_signal(clicked), Some(("ActionInvoked", 7)));
        let closed = "/org/freedesktop/Notifications: org.freedesktop.Notifications.NotificationClosed (uint32 7, uint32 2)";
        assert_eq!(parse_signal(closed), Some(("NotificationClosed", 7)));
        assert_eq!(parse_signal("Monitoring signals on object /org/freedesktop/Notifications"), None);
    }
}
