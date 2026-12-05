//! Реестр аккаунтов, открытый аккаунт и раздача событий ядра.
//!
//! Открыт бывает один аккаунт на процесс. Объекты QML создаёт движок, и
//! передать им что-либо в конструктор нельзя, поэтому до ядра они ходят
//! сюда.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ratatosk_ffi::{AccountRegistry, EventObserver, FfiAccount, FfiEvent, FfiTransport, RatatoskClient};

pub struct Core {
    pub client: Arc<RatatoskClient>,
    /// Идентификатор аккаунта в hex — им помечены его настройки.
    pub id: String,
}

static REGISTRY: Mutex<Option<Result<Arc<AccountRegistry>, String>>> = Mutex::new(None);
static CORE: Mutex<Option<Arc<Core>>> = Mutex::new(None);
/// Открытый второй экран телефона. Одновременно с [`CORE`] не бывает:
/// открыт либо полный клиент, либо он.
static COMPANION: Mutex<Option<Arc<crate::companion::Companion>>> = Mutex::new(None);

/// Подписчик возвращает `false`, когда слушать больше некому, — и его
/// убирают.
type Subscriber = Box<dyn Fn(&FfiEvent) -> bool + Send>;
static SUBSCRIBERS: Mutex<Vec<Subscriber>> = Mutex::new(Vec::new());

struct Hub;

impl EventObserver for Hub {
    // Зовётся с потока ядра. Подписчики сами переходят на поток Qt.
    fn on_event(&self, event: FfiEvent) {
        dispatch(&event);
    }
}

/// Каталог данных. **Свой**, а не каталог приложения на Compose: один
/// аккаунт нельзя открыть дважды, а запускаются они пока рядом.
pub fn root() -> PathBuf {
    if let Some(root) = std::env::var_os("RATATOSK_QT_ROOT") {
        return PathBuf::from(root);
    }
    // На Windows ни XDG, ни HOME нет: данные программ лежат в %APPDATA%.
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| if cfg!(windows) { std::env::var_os("APPDATA").map(PathBuf::from) } else { None })
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    data.join("ratatosk-qt-spike")
}

fn open_registry() -> Result<Arc<AccountRegistry>, String> {
    let root = root();
    std::fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    restrict_to_owner(&root);
    let root = root.to_str().ok_or("путь к данным не в UTF-8")?.to_owned();
    AccountRegistry::open(root).map_err(|e| e.to_string())
}

/// `rwx------` там, где это есть: в каталоге лежат базы и настройки.
fn restrict_to_owner(dir: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Err(error) = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)) {
            eprintln!("права на {} не выставились: {error}", dir.display());
        }
    }
    #[cfg(not(unix))]
    let _ = dir;
}

/// Реестр открывается один раз; отказ запоминается и отдаётся каждому.
pub fn registry() -> Result<Arc<AccountRegistry>, String> {
    REGISTRY.lock().unwrap().get_or_insert_with(open_registry).clone()
}

/// Аккаунты из реестра. Скрытых здесь нет.
pub fn accounts() -> Vec<FfiAccount> {
    registry().and_then(|registry| registry.list().map_err(|e| e.to_string())).unwrap_or_default()
}

pub fn create(label: String) -> Result<FfiAccount, String> {
    registry()?.create(label).map_err(|e| e.to_string())
}

/// Открывает аккаунт и поднимает для него ядро. **Долго**: с PIN ключ
/// выводится секунды, звать не с потока окна.
///
/// `device_key` — секрет устройства из хранилища ОС: аккаунт, привязанный
/// к машине, без него не открывается ни с PIN, ни без.
pub fn open(
    id: &[u8],
    pin: Option<String>,
    device_key: Option<Vec<u8>>,
    display_name: String,
) -> Result<(), String> {
    let registry = registry()?;
    let client = registry
        .open_account(id.to_vec(), pin, device_key, display_name)
        .map_err(|e| e.to_string())?;
    client.set_observer(Arc::new(Hub));
    // Локальная сеть у ядра выключена, а здесь включается при первом
    // открытии аккаунта: без единой ступени контакт не дозовётся и чат
    // не заведётся. Дальше действует то, что человек выбрал в настройках.
    let lan_decided = format!("lan_decided.{}", to_hex(id));
    if crate::prefs::get(&lan_decided).is_none() {
        enable_lan(&client)?;
        crate::prefs::set(&lan_decided, Some("1"));
    }
    client.network_changed().map_err(|e| e.to_string())?;
    registry.set_foreground(Some(id.to_vec())).map_err(|e| e.to_string())?;
    *CORE.lock().unwrap() = Some(Arc::new(Core { client, id: to_hex(id) }));
    Ok(())
}

/// Закрывает аккаунт: ядро останавливается, когда уходит последняя ссылка.
pub fn close() {
    crate::avatars::clear();
    crate::files::forget_all();
    // Второй экран уходит так же: телефон перестаёт слышать этот компьютер,
    // когда отпущена последняя ссылка.
    COMPANION.lock().unwrap().take();
    if let Some(core) = CORE.lock().unwrap().take() {
        if let Ok(registry) = registry() {
            let _ = registry.set_foreground(None);
        }
        drop(core);
    }
}

/// Стирает аккаунт. Открытый стереть нельзя — это проверяет ядро.
pub fn wipe(id: &[u8]) -> Result<(), String> {
    registry()?.wipe(id.to_vec()).map_err(|e| e.to_string())
}

/// Ищет скрытый аккаунт по PIN. **Долго**, звать не с потока окна.
pub fn find_hidden(pin: String) -> Result<Option<Vec<u8>>, String> {
    registry()?.find_hidden(pin).map_err(|e| e.to_string())
}

/// Включает локальную сеть.
pub fn enable_lan(client: &RatatoskClient) -> Result<(), String> {
    client.set_transport_enabled(FfiTransport::Lan, true).map_err(|e| e.to_string())
}

/// Конец работы: подписчики уходят раньше ядра.
pub fn shutdown() {
    SUBSCRIBERS.lock().unwrap().clear();
    close();
}

pub fn companion() -> Option<Arc<crate::companion::Companion>> {
    COMPANION.lock().ok()?.clone()
}

/// Делает второй экран открытым аккаунтом.
pub fn adopt_companion(companion: Arc<crate::companion::Companion>) {
    *COMPANION.lock().unwrap() = Some(companion);
}

/// Раздаёт событие подписчикам — тем же путём, каким его раздаёт ядро
/// полного клиента. Нужен второму экрану: его события переводятся в эти.
pub fn dispatch(event: &FfiEvent) {
    crate::avatars::on_event(event);
    if let Ok(mut subscribers) = SUBSCRIBERS.lock() {
        subscribers.retain(|subscriber| subscriber(event));
    }
}

pub fn core() -> Option<Arc<Core>> {
    CORE.lock().ok()?.clone()
}

pub fn subscribe(subscriber: impl Fn(&FfiEvent) -> bool + Send + 'static) {
    SUBSCRIBERS.lock().unwrap().push(Box::new(subscriber));
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn from_hex(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok())
        .collect()
}
