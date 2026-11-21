//! Настройки меша Yggdrasil и ступени nostr.
//!
//! То, что человек вводит, проверяется здесь, до ядра: негодные реле ядро
//! отбрасывает молча, а на негодный ключ отвечает словами не для человека.
//! Поэтому отказ — строкой рядом с полем, а не тишиной.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // off, embedded (свой узел), external (внешний демон).
        #[qproperty(QString, mode)]
        // Действующий ключ узла в hex — тот, что уехал собеседникам.
        #[qproperty(QString, key)]
        // Адрес 200::/7, выведенный из ключа, — для сверки с yggdrasilctl.
        #[qproperty(QString, address)]
        #[qproperty(bool, ready)]
        // Пиры своего узла, по одному на строку.
        #[qproperty(QString, peers)]
        // Они же сейчас: «адрес, табуляция, 1 — на связи, табуляция,
        // 1 — входящий, табуляция, задержка в мс». `aliveKnown` — сказал ли
        // узел о себе хоть что-то.
        #[qproperty(QString, alive)]
        #[qproperty(bool, alive_known, cxx_name = "aliveKnown")]
        // Слова ядра, которые окно показывает до переключения.
        #[qproperty(QString, warning)]
        #[qproperty(QString, node_notice, cxx_name = "nodeNotice")]
        #[qproperty(QString, node_stop_notice, cxx_name = "nodeStopNotice")]
        type Mesh = super::MeshRust;

        /// Ответ yggdrasilctl: ключ или текст отказа (одно из двух пусто).
        #[qsignal]
        #[cxx_name = "daemonAnswered"]
        fn daemon_answered(self: Pin<&mut Mesh>, key: QString, refusal: QString);

        #[qinvokable]
        fn refresh(self: Pin<&mut Mesh>);

        /// Перечитывает живых пиров: окно зовёт раз в несколько секунд.
        #[qinvokable]
        fn poll(self: Pin<&mut Mesh>);

        // Действия отвечают строкой: пусто — принято, иначе текст отказа.

        #[qinvokable]
        #[cxx_name = "switchMode"]
        fn switch_mode(self: Pin<&mut Mesh>, mode: &QString) -> QString;

        /// Ключ узла: 64 hex-символа; пустая строка снимает ключ.
        #[qinvokable]
        #[cxx_name = "applyKey"]
        fn apply_key(self: Pin<&mut Mesh>, input: &QString) -> QString;

        /// Пиры, по одному на строку.
        #[qinvokable]
        #[cxx_name = "applyPeers"]
        fn apply_peers(self: Pin<&mut Mesh>, lines: &QString) -> QString;

        /// Спрашивает ключ у локального демона; ответ — `daemonAnswered`.
        #[qinvokable]
        #[cxx_name = "askDaemon"]
        fn ask_daemon(self: Pin<&mut Mesh>);
    }

    impl cxx_qt::Threading for Mesh {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, enabled)]
        // Мимо Tor.
        #[qproperty(bool, direct)]
        // Откуда читаем — все названные, по одному на строку.
        #[qproperty(QString, relays)]
        // Куда собеседник будет класть — те, что уехали в карточку.
        #[qproperty(QString, advertised)]
        #[qproperty(QString, npub)]
        // Свои реле сейчас: «адрес, табуляция, 1 — на связи, табуляция,
        // пояснение».
        #[qproperty(QString, alive)]
        #[qproperty(bool, alive_known, cxx_name = "aliveKnown")]
        #[qproperty(QString, warning)]
        #[qproperty(QString, no_files_notice, cxx_name = "noFilesNotice")]
        #[qproperty(QString, direct_warning, cxx_name = "directWarning")]
        type Nostr = super::NostrRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut Nostr>);

        #[qinvokable]
        fn poll(self: Pin<&mut Nostr>);

        #[qinvokable]
        #[cxx_name = "switchOn"]
        fn switch_on(self: Pin<&mut Nostr>, enabled: bool) -> QString;

        #[qinvokable]
        #[cxx_name = "switchDirect"]
        fn switch_direct(self: Pin<&mut Nostr>, direct: bool) -> QString;

        /// Реле, по одному на строку; схему `wss://` можно не писать.
        #[qinvokable]
        #[cxx_name = "applyRelays"]
        fn apply_relays(self: Pin<&mut Nostr>, lines: &QString) -> QString;
    }
}

use std::pin::Pin;
use std::time::{Duration, Instant};

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use ratatosk_ffi::{FfiTransport, FfiYggMode};

use crate::account;

fn verdict<E: std::fmt::Display>(result: Result<(), E>) -> QString {
    match result {
        Ok(()) => QString::default(),
        Err(error) => QString::from(&error.to_string()),
    }
}

fn closed() -> QString {
    QString::from("аккаунт не открыт")
}

/// Строки списка: по одной на строку, без пустых и повторов.
fn split_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if !lines.iter().any(|known| known == line) {
            lines.push(line.to_owned());
        }
    }
    lines
}

fn port_ok(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 5
        && text.bytes().all(|b| b.is_ascii_digit())
        && text.parse::<u32>().is_ok_and(|port| (1..=65535).contains(&port))
}

/// Ключ узла меша: 64 hex-символа; пробелы и двоеточия из копирования
/// допустимы.
fn parse_ygg_key(input: &str) -> Option<Vec<u8>> {
    let clean: String = input.chars().filter(|c| !c.is_whitespace() && *c != ':').collect();
    if clean.len() != 64 {
        return None;
    }
    account::from_hex(&clean)
}

/// Пир меша: `tcp://узел:порт` и родня; порт в пределах.
fn valid_ygg_peer(peer: &str) -> bool {
    let Some((scheme, rest)) = peer.split_once("://") else { return false };
    let known = ["tcp", "tls", "quic", "ws", "wss", "socks", "sockstls"];
    if !known.contains(&scheme.to_ascii_lowercase().as_str()) || rest.chars().any(char::is_whitespace) {
        return false;
    }
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    let Some((host, port)) = authority.rsplit_once(':') else { return false };
    !host.is_empty() && !host.contains('#') && port_ok(port)
}

/// `relay.example` → `wss://relay.example`; уже со схемой — как есть.
fn normalize_relay(input: &str) -> String {
    let relay = input.trim();
    if relay.is_empty() || relay.contains("://") {
        relay.to_owned()
    } else {
        format!("wss://{relay}")
    }
}

/// Реле nostr: `wss://…`. Открытый `ws://` — только до самого устройства:
/// наружу он показал бы наблюдателю по дороге граф переписки (так же
/// решает ядро).
fn valid_relay(relay: &str) -> bool {
    let Some((scheme, rest)) = relay.split_once("://") else { return false };
    let scheme = scheme.to_ascii_lowercase();
    if !(scheme == "wss" || scheme == "ws") || rest.chars().any(char::is_whitespace) {
        return false;
    }
    let authority = rest.split('/').next().unwrap_or_default();
    if authority.contains(['?', '#']) {
        return false;
    }
    // Адрес IPv6 пишется в скобках, и двоеточия внутри них — не порт.
    let (host, port) = match authority.strip_prefix('[') {
        Some(inner) => {
            let Some((address, tail)) = inner.split_once(']') else { return false };
            if address.is_empty() || !address.chars().all(|c| c.is_ascii_hexdigit() || c == ':') {
                return false;
            }
            (format!("[{address}]"), tail.strip_prefix(':').or(if tail.is_empty() { None } else { Some("\u{0}") }))
        }
        None => match authority.split_once(':') {
            Some((host, port)) => (host.to_owned(), Some(port)),
            None => (authority.to_owned(), None),
        },
    };
    if host.is_empty() || port.is_some_and(|port| !port_ok(port)) {
        return false;
    }
    let local = ["127.0.0.1", "localhost", "[::1]"];
    scheme == "wss" || local.contains(&host.to_ascii_lowercase().as_str())
}

/// Ключ из ответа `yggdrasilctl -json getSelf`. Формат менялся между
/// версиями, поэтому поле `key` из 64 hex-символов ищется где угодно,
/// а не по пути.
fn key_from_get_self(json: &str) -> Option<String> {
    let mut rest = json;
    while let Some(at) = rest.find("\"key\"") {
        rest = &rest[at + "\"key\"".len()..];
        let value = rest.trim_start().strip_prefix(':').map(str::trim_start).and_then(|v| v.strip_prefix('"'));
        if let Some(value) = value {
            let key: String = value.chars().take_while(|c| *c != '"').collect();
            if key.len() == 64 && key.chars().all(|c| c.is_ascii_hexdigit()) {
                return Some(key.to_ascii_lowercase());
            }
        }
    }
    None
}

/// Спрашивает ключ у локального демона. Ждёт не дольше трёх секунд.
fn ask_yggdrasilctl() -> Result<String, String> {
    use std::io::Read;
    use std::process::{Command, Stdio};

    let mut child = Command::new("yggdrasilctl")
        .args(["-json", "getSelf"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() > Duration::from_secs(3) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("нет ответа".to_owned());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => return Err(error.to_string()),
        }
    }
    let mut output = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut output);
    }
    key_from_get_self(&output).ok_or_else(|| {
        let last = output.lines().rev().find(|line| !line.trim().is_empty()).unwrap_or("ключа в ответе нет");
        last.chars().take(200).collect()
    })
}

// --- Меш ---------------------------------------------------------------------

pub struct MeshRust {
    mode: QString,
    key: QString,
    address: QString,
    ready: bool,
    peers: QString,
    alive: QString,
    alive_known: bool,
    warning: QString,
    node_notice: QString,
    node_stop_notice: QString,
}

impl Default for MeshRust {
    fn default() -> Self {
        Self {
            mode: QString::from("off"),
            key: QString::default(),
            address: QString::default(),
            ready: false,
            peers: QString::default(),
            alive: QString::default(),
            alive_known: false,
            warning: QString::from(&ratatosk_ffi::ygg_warning()),
            node_notice: QString::from(&ratatosk_ffi::ygg_node_notice()),
            node_stop_notice: QString::from(&ratatosk_ffi::ygg_node_stop_notice()),
        }
    }
}

impl qobject::Mesh {
    pub fn refresh(mut self: Pin<&mut Self>) {
        let Some(core) = account::core() else {
            self.as_mut().set_mode(QString::from("off"));
            self.as_mut().set_key(QString::default());
            self.as_mut().set_address(QString::default());
            self.as_mut().set_ready(false);
            self.as_mut().set_peers(QString::default());
            self.as_mut().set_alive(QString::default());
            return self.set_alive_known(false);
        };
        let client = &core.client;
        let mode = match client.ygg_mode() {
            Ok(FfiYggMode::Embedded) => "embedded",
            Ok(FfiYggMode::External) => "external",
            _ => "off",
        };
        let key = client.ygg_key().unwrap_or_default();
        let address = if key.is_empty() { None } else { ratatosk_ffi::ygg_address(key.clone()) };
        self.as_mut().set_mode(QString::from(mode));
        self.as_mut().set_key(QString::from(&account::to_hex(&key)));
        self.as_mut().set_address(QString::from(&address.unwrap_or_default()));
        self.as_mut().set_ready(client.transport_ready(FfiTransport::Ygg).unwrap_or(false));
        self.as_mut().set_peers(QString::from(&client.ygg_peers().unwrap_or_default().join("\n")));
        self.poll();
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let alive = account::core().and_then(|core| core.client.ygg_peers_alive().ok().flatten());
        let lines = alive.as_ref().map(|peers| {
            peers
                .iter()
                .map(|peer| {
                    format!(
                        "{}\t{}\t{}\t{:.0}",
                        peer.uri.replace(['\t', '\n'], " "),
                        u8::from(peer.up),
                        u8::from(peer.inbound),
                        peer.latency_ms
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        });
        self.as_mut().set_alive_known(lines.is_some());
        self.set_alive(QString::from(&lines.unwrap_or_default()));
    }

    /// Режим и включённость ступени меняются вместе: «узел встроенный,
    /// но выключен» ядро объяснять не предлагает, и мы не будем.
    pub fn switch_mode(self: Pin<&mut Self>, mode: &QString) -> QString {
        let Some(core) = account::core() else { return closed() };
        let mode = match mode.to_string().as_str() {
            "embedded" => FfiYggMode::Embedded,
            "external" => FfiYggMode::External,
            _ => FfiYggMode::Off,
        };
        let on = !matches!(mode, FfiYggMode::Off);
        let done = core
            .client
            .set_ygg_mode(mode)
            .and_then(|()| core.client.set_transport_enabled(FfiTransport::Ygg, on))
            .and_then(|()| core.client.network_changed());
        self.refresh();
        verdict(done)
    }

    pub fn apply_key(self: Pin<&mut Self>, input: &QString) -> QString {
        let Some(core) = account::core() else { return closed() };
        let input = input.to_string();
        let key = if input.trim().is_empty() {
            Vec::new()
        } else {
            match parse_ygg_key(&input) {
                Some(key) => key,
                None => return QString::from("Ключ — это 64 шестнадцатеричных символа"),
            }
        };
        let done = core.client.set_ygg_key(key).and_then(|()| core.client.network_changed());
        self.refresh();
        verdict(done)
    }

    pub fn apply_peers(self: Pin<&mut Self>, lines: &QString) -> QString {
        let Some(core) = account::core() else { return closed() };
        let peers = split_lines(&lines.to_string());
        let invalid: Vec<&str> =
            peers.iter().filter(|peer| !valid_ygg_peer(peer)).map(String::as_str).collect();
        if !invalid.is_empty() {
            return QString::from(&format!("Не подходят: {}", invalid.join(", ")));
        }
        let done = core.client.set_ygg_peers(peers).and_then(|()| core.client.network_changed());
        self.refresh();
        verdict(done)
    }

    pub fn ask_daemon(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let (key, refusal) = match ask_yggdrasilctl() {
                Ok(key) => (key, String::new()),
                Err(reason) => (String::new(), format!("yggdrasilctl не ответил: {reason}")),
            };
            let _ = qt_thread.queue(move |mesh| {
                mesh.daemon_answered(QString::from(&key), QString::from(&refusal));
            });
        });
    }
}

// --- Nostr -------------------------------------------------------------------

pub struct NostrRust {
    enabled: bool,
    direct: bool,
    relays: QString,
    advertised: QString,
    npub: QString,
    alive: QString,
    alive_known: bool,
    warning: QString,
    no_files_notice: QString,
    direct_warning: QString,
}

impl Default for NostrRust {
    fn default() -> Self {
        Self {
            enabled: false,
            direct: false,
            relays: QString::default(),
            advertised: QString::default(),
            npub: QString::default(),
            alive: QString::default(),
            alive_known: false,
            warning: QString::from(&ratatosk_ffi::nostr_warning()),
            no_files_notice: QString::from(&ratatosk_ffi::nostr_no_files_notice()),
            direct_warning: QString::from(&ratatosk_ffi::nostr_direct_warning()),
        }
    }
}

impl qobject::Nostr {
    pub fn refresh(mut self: Pin<&mut Self>) {
        let Some(core) = account::core() else {
            self.as_mut().set_enabled(false);
            self.as_mut().set_direct(false);
            self.as_mut().set_relays(QString::default());
            self.as_mut().set_advertised(QString::default());
            self.as_mut().set_npub(QString::default());
            self.as_mut().set_alive(QString::default());
            return self.set_alive_known(false);
        };
        let client = &core.client;
        self.as_mut().set_enabled(client.transport_enabled(FfiTransport::Nostr).unwrap_or(false));
        self.as_mut().set_direct(client.nostr_direct().unwrap_or(false));
        self.as_mut().set_relays(QString::from(&client.nostr_relays().unwrap_or_default().join("\n")));
        self.as_mut()
            .set_advertised(QString::from(&client.nostr_advertised_relays().unwrap_or_default().join("\n")));
        self.as_mut().set_npub(QString::from(&client.nostr_npub().unwrap_or_default()));
        self.poll();
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let alive = account::core().and_then(|core| core.client.nostr_relays_alive().ok().flatten());
        let lines = alive.as_ref().map(|relays| {
            relays
                .iter()
                .map(|relay| {
                    format!(
                        "{}\t{}\t{}",
                        relay.url.replace(['\t', '\n'], " "),
                        u8::from(relay.up),
                        relay.note.replace(['\t', '\n'], " ")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        });
        self.as_mut().set_alive_known(lines.is_some());
        self.set_alive(QString::from(&lines.unwrap_or_default()));
    }

    pub fn switch_on(self: Pin<&mut Self>, enabled: bool) -> QString {
        let Some(core) = account::core() else { return closed() };
        let done = core
            .client
            .set_transport_enabled(FfiTransport::Nostr, enabled)
            .and_then(|()| core.client.network_changed());
        self.refresh();
        verdict(done)
    }

    pub fn switch_direct(self: Pin<&mut Self>, direct: bool) -> QString {
        let Some(core) = account::core() else { return closed() };
        let done = core.client.set_nostr_direct(direct).and_then(|()| core.client.network_changed());
        self.refresh();
        verdict(done)
    }

    pub fn apply_relays(self: Pin<&mut Self>, lines: &QString) -> QString {
        let Some(core) = account::core() else { return closed() };
        let mut relays: Vec<String> = Vec::new();
        for relay in split_lines(&lines.to_string()).iter().map(|line| normalize_relay(line)) {
            if !relays.contains(&relay) {
                relays.push(relay);
            }
        }
        let invalid: Vec<&str> = relays.iter().filter(|relay| !valid_relay(relay)).map(String::as_str).collect();
        if !invalid.is_empty() {
            return QString::from(&format!("Не подходят: {}", invalid.join(", ")));
        }
        let done = core.client.set_nostr_relays(relays.clone()).and_then(|()| core.client.network_changed());
        // Негодное ядро отбрасывает молча и оставляет прежний список —
        // сверяем, чтобы сказать об этом, а не показать старое как новое.
        let kept = core.client.nostr_relays().unwrap_or_default();
        self.refresh();
        match done {
            Ok(()) if kept != relays => QString::from("Ядро приняло не все адреса реле"),
            other => verdict(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ygg_key_accepts_copy_paste_noise() {
        let key = "ab".repeat(32);
        assert_eq!(parse_ygg_key(&key).map(|k| k.len()), Some(32));
        let spaced = key.as_bytes().chunks(4).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join(":");
        assert!(parse_ygg_key(&format!("  {spaced}\n")).is_some());
        assert!(parse_ygg_key("abcd").is_none());
        assert!(parse_ygg_key(&"zz".repeat(32)).is_none());
    }

    #[test]
    fn ygg_peers() {
        assert!(valid_ygg_peer("tcp://example.org:1234"));
        assert!(valid_ygg_peer("TLS://[2001:db8::1]:443/path?key=abc"));
        assert!(valid_ygg_peer("quic://10.0.0.1:65535"));
        assert!(!valid_ygg_peer("tcp://example.org"));
        assert!(!valid_ygg_peer("tcp://example.org:0"));
        assert!(!valid_ygg_peer("tcp://example.org:70000"));
        assert!(!valid_ygg_peer("http://example.org:80"));
        assert!(!valid_ygg_peer("tcp://exam ple.org:80"));
        assert!(!valid_ygg_peer("example.org:80"));
    }

    #[test]
    fn nostr_relays() {
        assert_eq!(normalize_relay(" relay.example "), "wss://relay.example");
        assert_eq!(normalize_relay("ws://localhost:7777"), "ws://localhost:7777");
        assert!(valid_relay("wss://relay.example"));
        assert!(valid_relay("wss://relay.example:443/path"));
        assert!(valid_relay("wss://[2001:db8::1]:443"));
        assert!(valid_relay("ws://127.0.0.1:7777"));
        assert!(valid_relay("ws://localhost"));
        assert!(valid_relay("ws://[::1]:7777"));
        // Открытый ws:// наружу показал бы граф переписки.
        assert!(!valid_relay("ws://relay.example"));
        assert!(!valid_relay("https://relay.example"));
        assert!(!valid_relay("wss://relay.example:0"));
        assert!(!valid_relay("wss://relay.example:99999"));
        assert!(!valid_relay("wss://"));
        assert!(!valid_relay("wss://[2001:db8::1]junk"));
        assert!(!valid_relay("wss://relay.example?x=1"));
    }

    #[test]
    fn key_is_found_anywhere_in_get_self() {
        let key = "0123456789abcdef".repeat(4);
        let flat = format!("{{\"build_name\":\"yggdrasil\",\"key\":\"{}\"}}", key.to_uppercase());
        let nested = format!("{{\"self\":{{\"x\":{{\"key\" : \"{key}\"}}}}}}");
        assert_eq!(key_from_get_self(&flat).as_deref(), Some(key.as_str()));
        assert_eq!(key_from_get_self(&nested).as_deref(), Some(key.as_str()));
        assert_eq!(key_from_get_self("{\"key\":\"short\"}"), None);
    }

    #[test]
    fn lines_are_trimmed_and_unique() {
        assert_eq!(split_lines(" a \n\nb\na\n"), vec!["a".to_owned(), "b".to_owned()]);
    }
}
