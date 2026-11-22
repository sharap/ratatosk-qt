//! Вложения: отправка, приём, сохранение на диск, превью, настройки.
//!
//! Имя файла приходит от собеседника, поэтому перед тем как стать путём,
//! оно сводится к одному безопасному сегменту, а исполняемое по расширению
//! системным приложением не открывается никогда: чужой файл, запущенный
//! щелчком, — это чужой код на этой машине.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // Порог автоприёма в байтах: -1 — только вручную, иначе «до стольки».
        #[qproperty(f64, auto_accept, cxx_name = "autoAccept")]
        // Куда сохранять; пусто — «Загрузки/Ratatosk».
        #[qproperty(QString, download_dir, cxx_name = "downloadDir")]
        #[qproperty(f64, max_file_bytes, cxx_name = "maxFileBytes")]
        #[qproperty(i32, max_files, cxx_name = "maxFiles")]
        #[qproperty(i32, max_preview_bytes, cxx_name = "maxPreviewBytes")]
        // Растёт, когда с телефона приезжает превью: по нему строки
        // переписки спрашивают превью заново.
        #[qproperty(i32, preview_rev, cxx_name = "previewRev")]
        type Files = super::FilesRust;

        /// Приём: сколько легло, от 0 до 1.
        #[qsignal]
        fn receiving(self: Pin<&mut Files>, file_id: QString, fraction: f64);

        /// Отдача собеседнику: сколько ушло, от 0 до 1.
        #[qsignal]
        fn sending(self: Pin<&mut Files>, file_id: QString, fraction: f64);

        /// Передача стоит: слова ядра о причине.
        #[qsignal]
        fn stalled(self: Pin<&mut Files>, file_id: QString, reason: QString);

        /// Запись на диск: сколько записано, от 0 до 1.
        #[qsignal]
        fn saving(self: Pin<&mut Files>, file_id: QString, fraction: f64);

        /// Файл записан: `purpose` — зачем его просили (download, open, view).
        #[qsignal]
        fn saved(self: Pin<&mut Files>, file_id: QString, path: QString, purpose: QString);

        #[qsignal]
        fn failed(self: Pin<&mut Files>, file_id: QString, reason: QString);

        /// Потерянные вложения стёрты: сколько файлов, кусков и байтов.
        #[qsignal]
        fn swept(self: Pin<&mut Files>, files: f64, chunks: f64, bytes: f64);

        #[qinvokable]
        fn refresh(self: Pin<&mut Files>);

        // Действия отвечают строкой: пусто — принято, иначе текст отказа.

        /// Отправляет файлы с подписью. `paths` и `previews` — по строке на
        /// файл; пустая строка превью — без превью.
        #[qinvokable]
        fn send(self: &Files, chat_id: &QString, paths: &QString, previews: &QString, text: &QString) -> QString;

        #[qinvokable]
        fn accept(self: &Files, file_id: &QString) -> QString;

        #[qinvokable]
        fn decline(self: &Files, file_id: &QString) -> QString;

        /// Останавливает приём, не отказываясь: `accept` продолжит.
        #[qinvokable]
        fn pause(self: &Files, file_id: &QString) -> QString;

        /// Превью вложения адресом `data:`; пусто — превью нет.
        #[qinvokable]
        fn preview(self: &Files, file_id: &QString) -> QString;

        /// Записывает вложение на диск на своём потоке; итог — `saved`
        /// или `failed`. `purpose`: download — в папку загрузок, остальное
        /// (open, view, voice, video) — во временную копию.
        #[qinvokable]
        fn save(self: Pin<&mut Files>, file_id: &QString, name: &QString, purpose: &QString);

        /// Картинка ли это по имени — такие показываем своим просмотрщиком.
        #[qinvokable]
        #[cxx_name = "isImage"]
        fn is_image(self: &Files, name: &QString) -> bool;

        /// Выполняет ли система такой файл по щелчку.
        #[qinvokable]
        #[cxx_name = "isExecutable"]
        fn is_executable(self: &Files, name: &QString) -> bool;

        /// Размер файла по пути или адресу `file:`; -1 — не прочитался.
        #[qinvokable]
        #[cxx_name = "sizeOf"]
        fn size_of(self: &Files, path: &QString) -> f64;

        #[qinvokable]
        #[cxx_name = "setAutoAcceptBytes"]
        fn set_auto_accept_bytes(self: Pin<&mut Files>, limit: f64) -> QString;

        #[qinvokable]
        #[cxx_name = "setDownloadFolder"]
        fn set_download_folder(self: Pin<&mut Files>, path: &QString);

        /// Стирает вложения, которых нет в базе; итог — `swept`.
        #[qinvokable]
        fn sweep(self: Pin<&mut Files>);
    }

    impl cxx_qt::Threading for Files {}
    impl cxx_qt::Initialize for Files {}
}

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::{Command, Stdio};
use std::sync::Mutex;

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use ratatosk_ffi::companion::FfiCompanionEvent;
use ratatosk_ffi::{FfiEvent, RatatoskClient};

use crate::companion::Companion;
use crate::{account, avatars, data, prefs};

pub struct FilesRust {
    auto_accept: f64,
    download_dir: QString,
    max_file_bytes: f64,
    max_files: i32,
    max_preview_bytes: i32,
    preview_rev: i32,
}

impl Default for FilesRust {
    fn default() -> Self {
        Self {
            auto_accept: -1.0,
            download_dir: QString::default(),
            max_file_bytes: ratatosk_ffi::max_file_bytes() as f64,
            max_files: ratatosk_ffi::max_files_per_message() as i32,
            max_preview_bytes: ratatosk_ffi::max_preview_bytes() as i32,
            preview_rev: 0,
        }
    }
}

/// Превью по файлам: окно спрашивает на каждой перерисовке строки.
static PREVIEWS: Mutex<Option<HashMap<Vec<u8>, String>>> = Mutex::new(None);

/// Выход из аккаунта: превью и расшифрованные копии другому не достаются.
pub fn forget_all() {
    *PREVIEWS.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
    clear_media_cache();
}

fn verdict<E: std::fmt::Display>(result: Result<(), E>) -> QString {
    match result {
        Ok(()) => QString::default(),
        Err(error) => QString::from(&error.to_string()),
    }
}

fn closed() -> QString {
    QString::from("аккаунт не открыт")
}

fn id(file_id: &QString) -> Option<Vec<u8>> {
    account::from_hex(&file_id.to_string()).filter(|id| !id.is_empty())
}

/// Путь из того, что дало окно: адрес `file:` или обычный путь.
pub fn local_path(text: &str) -> PathBuf {
    let path = text.trim();
    match path.strip_prefix("file://") {
        Some(rest) => PathBuf::from(percent_decode(rest)),
        None => PathBuf::from(path),
    }
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = (bytes[at] == b'%').then(|| text.get(at + 1..at + 3)).flatten();
        match hex.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn extension(name: &str) -> String {
    safe_name(name).rsplit_once('.').map(|(_, ext)| ext.to_lowercase()).unwrap_or_default()
}

const IMAGE_EXTENSIONS: [&str; 6] = ["jpg", "jpeg", "png", "gif", "webp", "bmp"];

/// Расширения, которые система по двойному щелчку **выполняет**, а не
/// показывает. Список намеренно широкий: лишняя строка стоит человеку
/// одного щелчка «показать в папке», пропущенная — чужого кода на машине.
const EXECUTABLE_EXTENSIONS: [&str; 71] = [
    // Windows
    "exe", "com", "scr", "pif", "bat", "cmd", "msi", "msix", "msp", "appx", "appxbundle", "lnk", "url",
    "hta", "cpl", "msc", "reg", "inf", "scf", "vb", "vbs", "vbe", "js", "jse", "ws", "wsf", "wsh", "ps1",
    "psm1", "application", "gadget", "chm", "iso", "img", "vhd", "vhdx",
    // Linux и общее
    "sh", "bash", "zsh", "csh", "ksh", "fish", "run", "bin", "desktop", "appimage", "deb", "rpm", "snap",
    "flatpakref", "jar", "jnlp", "py", "pyw", "pl", "rb", "php",
    // macOS
    "app", "command", "tool", "pkg", "mpkg", "dmg", "workflow", "scpt", "terminal",
    // Разметка, которую открывает браузер и выполняет в ней скрипты
    "html", "htm", "xhtml", "svg", "mht",
];

/// Приводит имя файла, пришедшее от собеседника, к одному безопасному
/// сегменту пути.
///
/// Имя вида `../../.bashrc`, приклеенное к каталогу, уводит **за его
/// пределы**. Поэтому берётся последний сегмент и выбрасывается всё, что
/// файловая система понимает особо: разделители, `:` (на Windows это
/// альтернативный поток), управляющие символы, имена устройств (`CON`,
/// `NUL.txt`) и точки с пробелами в конце, которые Windows молча отрезает.
pub fn safe_name(raw: &str) -> String {
    let last = raw.rsplit(['/', '\\']).next().unwrap_or_default().trim();
    let cleaned: String = last
        .chars()
        .map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() { '_' } else { c })
        .collect();
    let mut name = cleaned.trim_end_matches(['.', ' ']).to_owned();
    if name.is_empty() || name.chars().all(|c| c == '.') {
        return "file".to_owned();
    }
    let stem = name.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let numbered = |prefix: &str| {
        stem.strip_prefix(prefix).is_some_and(|rest| rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit())
    };
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || numbered("COM") || numbered("LPT") {
        name.insert(0, '_');
    }
    name.chars().take(200).collect()
}

/// Файл с этим именем в каталоге, не затирающий существующий:
/// `photo.jpg`, `photo (1).jpg`, `photo (2).jpg`…
fn unique_file(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let (base, ext) = match name.rfind('.').filter(|at| *at > 0) {
        Some(at) => (&name[..at], &name[at..]),
        None => (name, ""),
    };
    (1u32..)
        .map(|n| dir.join(format!("{base} ({n}){ext}")))
        .find(|candidate| !candidate.exists())
        .unwrap_or(first)
}

/// Расшифрованные копии вложений, открытые системным приложением или своим
/// просмотрщиком. Лежат открытым текстом, поэтому не в общем `/tmp`, где их
/// видят все пользователи машины, а в каталоге приложения с правами только
/// владельца; чистятся при выходе из аккаунта и при старте.
fn media_cache_dir() -> PathBuf {
    account::root().join("cache").join("media")
}

pub fn clear_media_cache() {
    // Недоотправленные записи голоса — тоже расшифрованный звук на диске.
    let _ = std::fs::remove_dir_all(account::root().join("cache").join("voice"));
    let dir = media_cache_dir();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            if std::fs::remove_file(entry.path()).is_err() {
                eprintln!("временная копия вложения не стёрлась");
            }
        }
    }
}

pub fn restrict_to_owner(dir: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    #[cfg(not(unix))]
    let _ = dir;
}

fn default_download_dir() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let downloads = std::env::var_os("XDG_DOWNLOAD_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            // «Загрузки» на русской системе, «Downloads» на прочих.
            let home = home.clone()?;
            ["Загрузки", "Downloads"].iter().map(|name| home.join(name)).find(|dir| dir.is_dir())
        })
        .or_else(|| home.map(|home| home.join("Downloads")))
        .unwrap_or_else(|| PathBuf::from("."));
    downloads.join("Ratatosk")
}

/// Пишет вложение в `destination`. Сначала во временный `.part` рядом,
/// потом переносит на место одним ходом: недописанный файл не выглядит
/// готовым ни человеку, ни проверке уже лежащей копии.
fn write_file(
    client: &RatatoskClient,
    file_id: &[u8],
    destination: &Path,
    mut progress: impl FnMut(f64),
) -> Result<(), String> {
    use std::io::Write;

    if let Some(dir) = destination.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let reader = client
        .open_file(file_id.to_vec())
        .map_err(|e| e.to_string())?
        .ok_or("файл недоступен")?;
    let mut part = destination.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let written = (|| -> Result<(), String> {
        let mut output = std::fs::File::create(&part).map_err(|e| e.to_string())?;
        let total = reader.chunk_total();
        for index in 0..total {
            let chunk = reader.chunk(index).map_err(|e| e.to_string())?.ok_or("файл получен не целиком")?;
            output.write_all(&chunk).map_err(|e| e.to_string())?;
            progress((index + 1) as f64 / total as f64);
        }
        output.flush().map_err(|e| e.to_string())?;
        drop(output);
        std::fs::rename(&part, destination).map_err(|e| e.to_string())
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    written
}

/// Что сейчас забирается с телефона. Ядро второго экрана берёт по одному
/// вложению за раз: второй запрос до конца первого вернётся отказом.
#[derive(Default)]
struct Fetch {
    file_id: Option<Vec<u8>>,
    outcome: Option<Result<(), String>>,
}

static FETCH: Mutex<Fetch> = Mutex::new(Fetch { file_id: None, outcome: None });

/// Забирает вложение с телефона: ядро пишет файл само (с `.part` до конца
/// приёма) и сообщает о конце событием.
///
/// Верим не только событию: файл под настоящим именем и нужного размера
/// означает, что ядро уже закончило. Без этой проверки пропавшее событие
/// вешало бы ожидание навсегда — вложение доезжало бы и не открывалось.
fn fetch_from_phone(
    companion: &Companion,
    file_id: &[u8],
    destination: &Path,
    mut progress: impl FnMut(f64),
) -> Result<(), String> {
    let attachment = companion.attachment(file_id).ok_or("вложение не найдено в переписке")?;
    {
        let mut fetch = FETCH.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if fetch.file_id.as_deref().is_some_and(|busy| busy != file_id) {
            return Err("Уже забираем другое вложение — дождитесь конца".to_owned());
        }
        *fetch = Fetch { file_id: Some(file_id.to_vec()), outcome: None };
    }
    let release = || *FETCH.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Fetch::default();

    if let Some(dir) = destination.parent() {
        if let Err(error) = std::fs::create_dir_all(dir) {
            release();
            return Err(error.to_string());
        }
    }
    let path = destination.to_string_lossy().into_owned();
    if let Err(error) =
        companion.handle.save_file(file_id.to_vec(), attachment.chunk_total, attachment.chunk_bytes, path)
    {
        release();
        return Err(error.to_string());
    }
    let mut part = destination.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let size = |path: &Path| std::fs::metadata(path).map(|meta| meta.len()).ok();
    let done = loop {
        let outcome = FETCH.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).outcome.take();
        if let Some(outcome) = outcome {
            break outcome;
        }
        if attachment.size_bytes > 0 && size(destination) == Some(attachment.size_bytes) {
            break Ok(());
        }
        // Аккаунт закрыли, пока файл ехал.
        if account::companion().is_none() {
            break Err("аккаунт закрыт".to_owned());
        }
        // О ходе ядро не сообщает: смотрим, сколько уже легло на диск.
        if let (Some(written), true) = (size(&part), attachment.size_bytes > 0) {
            progress((written as f64 / attachment.size_bytes as f64).clamp(0.0, 0.99));
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    };
    release();
    if done.is_ok() {
        progress(1.0);
    }
    done
}

impl cxx_qt::Initialize for qobject::Files {
    fn initialize(self: Pin<&mut Self>) {
        // Второй экран: как идёт выкладывание файла с телефона.
        let stalls = self.qt_thread();
        let previews = self.qt_thread();
        crate::companion::subscribe(move |event| match event {
            FfiCompanionEvent::FilePreview { .. } => previews
                .queue(|mut files| {
                    let rev = files.preview_rev.wrapping_add(1);
                    files.as_mut().set_preview_rev(rev);
                })
                .is_ok(),
            _ => true,
        });
        crate::companion::subscribe(move |event| {
            let mut fetch = FETCH.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let Some(current) = fetch.file_id.clone() else { return true };
            let stalled = |reason: &str| {
                let (file_id, reason) = (QString::from(&account::to_hex(&current)), QString::from(reason));
                stalls.queue(move |files| files.stalled(file_id, reason)).is_ok()
            };
            match event {
                FfiCompanionEvent::FileSaved { file_id, .. } if *file_id == current => {
                    fetch.outcome = Some(Ok(()));
                    true
                }
                FfiCompanionEvent::FileGone { file_id } if *file_id == current => {
                    fetch.outcome = Some(Err("Файл больше недоступен".to_owned()));
                    true
                }
                // Ядро отказалось словами — выкладывания уже не будет. Без
                // этого ожидание висело бы вечно.
                FfiCompanionEvent::Refused { reason } => {
                    fetch.outcome = Some(Err(reason.clone()));
                    true
                }
                FfiCompanionEvent::Unlinked | FfiCompanionEvent::Revoked => {
                    fetch.outcome = Some(Err("Телефон не на связи".to_owned()));
                    true
                }
                // Приём не сорвался, а ждёт: записанное лежит в файле
                // с припиской `.part` и допишется с того же места.
                FfiCompanionEvent::FetchPaused => {
                    stalled("Ждём связи с телефоном — приём продолжится с того же места")
                }
                FfiCompanionEvent::FetchResumed { .. } => stalled(""),
                _ => true,
            }
        });
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| match event {
            FfiEvent::FileProgress { file_id, received, total } => {
                let (file_id, fraction) = (account::to_hex(file_id), share(*received, *total));
                qt_thread.queue(move |files| files.receiving(QString::from(&file_id), fraction)).is_ok()
            }
            FfiEvent::FileSending { file_id, sent, total, .. } => {
                let (file_id, fraction) = (account::to_hex(file_id), share(*sent, *total));
                qt_thread.queue(move |files| files.sending(QString::from(&file_id), fraction)).is_ok()
            }
            FfiEvent::FileWaitsForChannel { file_id, reason } => {
                let file_id = account::to_hex(file_id);
                let reason = ratatosk_ffi::file_waiting_text(reason.clone());
                qt_thread
                    .queue(move |files| files.stalled(QString::from(&file_id), QString::from(&reason)))
                    .is_ok()
            }
            _ => true,
        });
    }
}

fn share(done: u64, total: u64) -> f64 {
    if total == 0 {
        1.0
    } else {
        (done as f64 / total as f64).clamp(0.0, 1.0)
    }
}

impl qobject::Files {
    pub fn refresh(mut self: Pin<&mut Self>) {
        let limit = account::core().and_then(|core| core.client.auto_accept_bytes().ok().flatten());
        self.as_mut().set_auto_accept(limit.map_or(-1.0, |bytes| bytes as f64));
        let dir = prefs::get("download_dir").unwrap_or_default();
        self.set_download_dir(QString::from(&dir));
    }

    pub fn send(&self, chat_id: &QString, paths: &QString, previews: &QString, text: &QString) -> QString {
        let Some(chat) = id(chat_id) else { return closed() };
        let previews = previews.to_string();
        let mut previews = previews.split('\n');
        let mut files = Vec::new();
        for path in paths.to_string().split('\n').filter(|path| !path.trim().is_empty()) {
            // Превью — временный файл, приготовленный окном: читается и стирается.
            let preview = previews
                .next()
                .filter(|preview| !preview.trim().is_empty())
                .and_then(|preview| avatars::take_file(preview, ratatosk_ffi::max_preview_bytes() as usize).ok());
            let path = local_path(path);
            let Some(path) = path.to_str() else { return QString::from("путь к файлу не в UTF-8") };
            files.push((path.to_owned(), preview));
        }
        if files.is_empty() {
            return QString::from("нечего отправлять");
        }
        verdict(data::send_files(chat, files, text.to_string()))
    }

    pub fn accept(&self, file_id: &QString) -> QString {
        match id(file_id) {
            Some(file_id) => verdict(data::accept_file(file_id)),
            None => closed(),
        }
    }

    pub fn decline(&self, file_id: &QString) -> QString {
        match id(file_id) {
            Some(file_id) => verdict(data::decline_file(file_id)),
            None => closed(),
        }
    }

    pub fn pause(&self, file_id: &QString) -> QString {
        match id(file_id) {
            Some(file_id) => verdict(data::pause_file(file_id)),
            None => closed(),
        }
    }

    pub fn preview(&self, file_id: &QString) -> QString {
        let Some(file_id) = id(file_id) else { return QString::default() };
        let known = PREVIEWS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get_or_insert_with(HashMap::new)
            .get(&file_id)
            .cloned();
        if let Some(url) = known {
            return QString::from(&url);
        }
        let loaded = data::preview(&file_id);
        // У второго экрана «нет» значит «ещё едет с телефона»: запоминать
        // нельзя, иначе приехавшее превью так и не покажется.
        if loaded.is_none() && data::is_companion() {
            return QString::default();
        }
        let url = loaded.map(|bytes| avatars::data_url(&bytes)).unwrap_or_default();
        PREVIEWS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get_or_insert_with(HashMap::new)
            .insert(file_id, url.clone());
        QString::from(&url)
    }

    pub fn save(self: Pin<&mut Self>, file_id: &QString, name: &QString, purpose: &QString) {
        let hex = file_id.to_string();
        let purpose = purpose.to_string();
        let qt_thread = self.qt_thread();
        let (Some(open), Some(raw_id)) = (data::open(), id(file_id)) else {
            return self.failed(file_id.clone(), closed());
        };
        let name = safe_name(&name.to_string());
        let destination = if purpose == "download" {
            let dir = Some(self.download_dir.to_string())
                .filter(|dir| !dir.is_empty())
                .map_or_else(default_download_dir, PathBuf::from);
            if let Err(error) = std::fs::create_dir_all(&dir) {
                let reason = format!("{}: {error}", dir.display());
                return self.failed(file_id.clone(), QString::from(&reason));
            }
            unique_file(&dir, &name)
        } else {
            let dir = media_cache_dir();
            let _ = std::fs::create_dir_all(&dir);
            restrict_to_owner(&dir);
            // Имя по идентификатору: разные файлы с одним именем не сталкиваются.
            dir.join(format!("{hex}_{name}"))
        };
        std::thread::spawn(move || {
            let mut last = 0.0;
            let progress_thread = qt_thread.clone();
            let progress_id = hex.clone();
            let progress = |fraction: f64| {
                // Не чаще раза на процент: событие на каждый кусок — лишнее.
                if fraction - last >= 0.01 || fraction >= 1.0 {
                    last = fraction;
                    let file_id = QString::from(&progress_id);
                    let _ = progress_thread.queue(move |files| files.saving(file_id, fraction));
                }
            };
            let done = match &open {
                data::Open::Client(client) => write_file(client, &raw_id, &destination, progress),
                data::Open::Companion(companion) => fetch_from_phone(companion, &raw_id, &destination, progress),
            };
            // Слабому видеоядру ролик подгоняется по ширине; дальше это
            // обычное видеосообщение.
            let (destination, purpose) = if purpose == "video-fit" {
                let fitted = if done.is_ok() { fit_video(&destination) } else { None };
                (fitted.unwrap_or(destination), "video".to_owned())
            } else {
                (destination, purpose)
            };
            let _ = qt_thread.queue(move |files| match done {
                Ok(()) => files.saved(
                    QString::from(&hex),
                    QString::from(&*destination.to_string_lossy()),
                    QString::from(&purpose),
                ),
                Err(reason) => files.failed(QString::from(&hex), QString::from(&reason)),
            });
        });
    }

    pub fn is_image(&self, name: &QString) -> bool {
        IMAGE_EXTENSIONS.contains(&extension(&name.to_string()).as_str())
    }

    pub fn is_executable(&self, name: &QString) -> bool {
        EXECUTABLE_EXTENSIONS.contains(&extension(&name.to_string()).as_str())
    }

    pub fn size_of(&self, path: &QString) -> f64 {
        std::fs::metadata(local_path(&path.to_string())).map_or(-1.0, |meta| meta.len() as f64)
    }

    pub fn set_auto_accept_bytes(self: Pin<&mut Self>, limit: f64) -> QString {
        let Some(core) = account::core() else { return closed() };
        let limit = (limit >= 0.0).then_some(limit as u64);
        let done = verdict(core.client.set_auto_accept_bytes(limit));
        self.refresh();
        done
    }

    pub fn set_download_folder(self: Pin<&mut Self>, path: &QString) {
        let path = path.to_string();
        if path.trim().is_empty() {
            prefs::set("download_dir", None);
        } else {
            prefs::set("download_dir", Some(&local_path(&path).to_string_lossy()));
        }
        self.refresh();
    }

    pub fn sweep(self: Pin<&mut Self>) {
        let Some(core) = account::core() else { return };
        let qt_thread = self.qt_thread();
        // Обходит каталог вложений целиком: не с потока окна.
        std::thread::spawn(move || {
            if let Ok(result) = core.client.sweep_orphan_files() {
                let _ = qt_thread.queue(move |files| {
                    files.swept(result.files as f64, result.chunks as f64, result.bytes as f64);
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_a_peer_cannot_leave_the_folder() {
        assert_eq!(safe_name("../../.bashrc"), ".bashrc");
        assert_eq!(safe_name("..\\..\\boot.ini"), "boot.ini");
        assert_eq!(safe_name("/etc/passwd"), "passwd");
        assert_eq!(safe_name(".."), "file");
        assert_eq!(safe_name(""), "file");
        assert_eq!(safe_name("a:b|c?.txt"), "a_b_c_.txt");
        assert_eq!(safe_name("NUL.txt"), "_NUL.txt");
        assert_eq!(safe_name("com1"), "_com1");
        assert_eq!(safe_name("common.txt"), "common.txt");
        assert_eq!(safe_name("отчёт. "), "отчёт");
        assert_eq!(safe_name("a\u{0}b\n.png"), "a_b_.png");
    }

    #[test]
    fn executables_are_recognised_by_the_last_extension() {
        assert_eq!(extension("photo.JPG"), "jpg");
        assert_eq!(extension("photo.jpg.exe"), "exe");
        assert_eq!(extension("README"), "");
        assert!(EXECUTABLE_EXTENSIONS.contains(&extension("invoice.pdf.Desktop").as_str()));
        assert!(EXECUTABLE_EXTENSIONS.contains(&extension("page.html").as_str()));
        assert!(!EXECUTABLE_EXTENSIONS.contains(&extension("notes.txt").as_str()));
        // Точка в конце, которую Windows отрезает, расширение не прячет.
        assert_eq!(extension("run.exe."), "exe");
    }

    #[test]
    fn existing_files_are_not_overwritten() {
        let dir = std::env::temp_dir().join(format!("ratatosk-qt-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(unique_file(&dir, "a.txt"), dir.join("a.txt"));
        std::fs::write(dir.join("a.txt"), b"1").unwrap();
        assert_eq!(unique_file(&dir, "a.txt"), dir.join("a (1).txt"));
        std::fs::write(dir.join("a (1).txt"), b"1").unwrap();
        assert_eq!(unique_file(&dir, "a.txt"), dir.join("a (2).txt"));
        std::fs::write(dir.join(".hidden"), b"1").unwrap();
        assert_eq!(unique_file(&dir, ".hidden"), dir.join(".hidden (1)"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn file_urls_become_paths() {
        assert_eq!(local_path("file:///home/u/%D1%84%D0%B0%D0%B9%D0%BB%20a.txt"), PathBuf::from("/home/u/файл a.txt"));
        assert_eq!(local_path("/plain/path"), PathBuf::from("/plain/path"));
        assert_eq!(local_path("file:///a%zz"), PathBuf::from("/a%zz"));
    }
}

/// Ширина, с которой ролик показывает и слабое видеоядро.
///
/// OpenGL ES 2 не умеет принимать строки текстуры с отступом, а декодер
/// выравнивает строки кадра на 64 точки (цветовые плоскости вдвое уже —
/// на 32). Qt этого не учитывает, и ролик любой другой ширины выходит
/// полосатым: проверено на PinePhone — 640 и 704 показываются, 480, 720
/// и 736 нет.
fn fitting_width(width: u32) -> u32 {
    (width / 64).max(1) * 64
}

/// Копия ролика с шириной, кратной 64, рядом с исходной; `None` — подгонять
/// не нужно или не вышло (тогда показывается исходный).
fn fit_video(source: &Path) -> Option<PathBuf> {
    let probe = Command::new("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width", "-of", "csv=p=0"])
        .arg(source)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let width: u32 = String::from_utf8_lossy(&probe.stdout).trim().trim_end_matches(',').parse().ok()?;
    let target = fitting_width(width);
    if target == width {
        return None;
    }
    // Кодировать нечем — показываем как есть: полосы лучше, чем ничего.
    let encoder = crate::voice::h264_encoder()?;
    let fitted = source.with_extension("fit.mp4");
    if fitted.exists() {
        return Some(fitted);
    }
    // Сначала под временным именем: оборванная перекодировка не должна
    // остаться в кэше под видом готовой.
    let partial = source.with_extension("part.mp4");
    let done = Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-i"])
        .arg(source)
        .args(["-vf", &format!("scale={target}:-2")])
        .args(crate::voice::h264_args(encoder, 1200))
        .args(["-pix_fmt", "yuv420p", "-c:a", "copy"])
        .arg(&partial)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if done && std::fs::rename(&partial, &fitted).is_ok() {
        Some(fitted)
    } else {
        let _ = std::fs::remove_file(&partial);
        None
    }
}

#[cfg(test)]
mod fit_tests {
    use super::fitting_width;

    #[test]
    fn width_is_rounded_down_to_64() {
        assert_eq!(fitting_width(720), 704);
        assert_eq!(fitting_width(480), 448);
        assert_eq!(fitting_width(736), 704);
        assert_eq!(fitting_width(640), 640);
        assert_eq!(fitting_width(1920), 1920);
        assert_eq!(fitting_width(40), 64);
    }
}
