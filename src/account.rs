//! Открытый аккаунт и раздача событий ядра.
//!
//! Проба держит один аккаунт на процесс. Объекты QML создаёт движок, и
//! передать им что-либо в конструктор нельзя, поэтому до ядра они ходят
//! сюда. В настоящем приложении на этом месте будет сессия с явным
//! временем жизни; здесь важно другое — что ядро зовётся напрямую.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ratatosk_ffi::{AccountRegistry, EventObserver, FfiEvent, FfiTransport, RatatoskClient};

/// Имя, под которым проба заводит свой аккаунт.
const LABEL: &str = "Проба Qt";

pub struct Core {
    pub client: Arc<RatatoskClient>,
    registry: Arc<AccountRegistry>,
}

static CORE: Mutex<Option<Arc<Core>>> = Mutex::new(None);
static OPEN_ERROR: Mutex<Option<String>> = Mutex::new(None);

/// Подписчик возвращает `false`, когда слушать больше некому, — и его
/// убирают.
type Subscriber = Box<dyn Fn(&FfiEvent) -> bool + Send>;
static SUBSCRIBERS: Mutex<Vec<Subscriber>> = Mutex::new(Vec::new());

struct Hub;

impl EventObserver for Hub {
    // Зовётся с потока ядра. Подписчики сами переходят на поток Qt.
    fn on_event(&self, event: FfiEvent) {
        if let Ok(mut subscribers) = SUBSCRIBERS.lock() {
            subscribers.retain(|subscriber| subscriber(&event));
        }
    }
}

/// Каталог данных пробы. **Свой**, а не каталог настольного приложения:
/// один аккаунт нельзя открыть дважды, а проба запускается рядом с ним.
fn root() -> PathBuf {
    if let Some(root) = std::env::var_os("RATATOSK_QT_ROOT") {
        return PathBuf::from(root);
    }
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    data.join("ratatosk-qt-spike")
}

fn open() -> Result<Core, String> {
    let root = root();
    std::fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    let root = root.to_str().ok_or("путь к данным не в UTF-8")?.to_owned();

    let registry = AccountRegistry::open(root).map_err(|e| e.to_string())?;
    let account = match registry.list().map_err(|e| e.to_string())?.into_iter().next() {
        Some(account) => account,
        None => registry.create(LABEL.to_owned()).map_err(|e| e.to_string())?,
    };
    let client = registry
        .open_account(account.id.clone(), None, None, account.label.clone())
        .map_err(|e| e.to_string())?;
    client.set_observer(Arc::new(Hub));
    enable_lan(&client)?;
    client.network_changed().map_err(|e| e.to_string())?;
    registry.set_foreground(Some(account.id)).map_err(|e| e.to_string())?;
    Ok(Core { client, registry })
}

/// Включает локальную сеть. У ядра она по умолчанию выключена, а у пробы
/// других ступеней нет: без неё контакт не дозовётся и чат не заведётся.
/// Настоящему приложению здесь нужен переключатель; предупреждение ядра
/// (`lan_warning`) проба показывает под списком чатов.
pub fn enable_lan(client: &RatatoskClient) -> Result<(), String> {
    client.set_transport_enabled(FfiTransport::Lan, true).map_err(|e| e.to_string())
}

/// Открывает аккаунт. Отказ не роняет окно: его текст покажет экран.
pub fn init() {
    match open() {
        Ok(core) => *CORE.lock().unwrap() = Some(Arc::new(core)),
        Err(error) => *OPEN_ERROR.lock().unwrap() = Some(error),
    }
}

/// Закрывает аккаунт: ядро останавливается, когда уходит последняя ссылка.
pub fn shutdown() {
    SUBSCRIBERS.lock().unwrap().clear();
    if let Some(core) = CORE.lock().unwrap().take() {
        let _ = core.registry.set_foreground(None);
    }
}

pub fn core() -> Option<Arc<Core>> {
    CORE.lock().ok()?.clone()
}

pub fn open_error() -> Option<String> {
    OPEN_ERROR.lock().ok()?.clone()
}

pub fn subscribe(subscriber: impl Fn(&FfiEvent) -> bool + Send + 'static) {
    SUBSCRIBERS.lock().unwrap().push(Box::new(subscriber));
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn from_hex(hex: &str) -> Option<Vec<u8>> {
    if hex.len() % 2 != 0 {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok())
        .collect()
}
