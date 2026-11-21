//! Резервная копия (§12): вывоз архива, ввоз аккаунта из архива и слияние
//! знакомств. Синхронизации и облака нет — это единственный способ
//! перенести переписку на другое устройство.
//!
//! Операции долгие и идут на своём потоке. Любой исход, кроме «идёт»,
//! отпускает окно: отказ — такое же завершение, как успех.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // idle, working, exported, imported, merged, failed.
        #[qproperty(QString, state)]
        // Текст отказа.
        #[qproperty(QString, message)]
        // Итог вывоза.
        #[qproperty(QString, path)]
        #[qproperty(QString, key_text, cxx_name = "keyText")]
        #[qproperty(bool, locked_by_phrase, cxx_name = "lockedByPhrase")]
        #[qproperty(f64, files)]
        #[qproperty(f64, bytes)]
        // Итог ввоза.
        #[qproperty(f64, contacts)]
        #[qproperty(f64, messages)]
        #[qproperty(f64, whole_files, cxx_name = "wholeFiles")]
        // Итог слияния.
        #[qproperty(bool, own_graph, cxx_name = "ownGraph")]
        #[qproperty(f64, added)]
        #[qproperty(f64, known)]
        #[qproperty(f64, refused)]
        type Backup = super::BackupRust;

        /// Список аккаунтов изменился: из архива восстановлен новый.
        #[qsignal]
        #[cxx_name = "accountsChanged"]
        fn accounts_changed(self: Pin<&mut Backup>);

        /// Сохраняет архив открытого аккаунта. `scope`: everything,
        /// noFiles, graph. Пустая фраза — архив только под ключ.
        #[qinvokable]
        #[cxx_name = "saveArchive"]
        fn save_archive(self: Pin<&mut Backup>, path: &QString, scope: &QString, phrase: &QString);

        /// Чем открывается архив и что в нём: «объём, табуляция, 1 — берёт
        /// фразу». Отказ — строкой с «!» в начале.
        #[qinvokable]
        fn peek(self: &Backup, path: &QString) -> QString;

        /// Заводит новый аккаунт из архива. `by_key` — открыть ключом,
        /// иначе фразой.
        #[qinvokable]
        fn restore(self: Pin<&mut Backup>, path: &QString, by_key: bool, secret: &QString, label: &QString);

        /// Добавляет контакты из архива в открытый аккаунт.
        #[qinvokable]
        fn merge(self: Pin<&mut Backup>, path: &QString, by_key: bool, secret: &QString);

        /// Возвращает в покой после показа итога.
        #[qinvokable]
        fn clear(self: Pin<&mut Backup>);
    }

    impl cxx_qt::Threading for Backup {}
}

use std::path::{Path, PathBuf};
use std::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use ratatosk_ffi::{FfiArchiveUnlock, FfiExportScope, FfiExported, FfiImported, FfiMerged};

use crate::account;

pub struct BackupRust {
    state: QString,
    message: QString,
    path: QString,
    key_text: QString,
    locked_by_phrase: bool,
    files: f64,
    bytes: f64,
    contacts: f64,
    messages: f64,
    whole_files: f64,
    own_graph: bool,
    added: f64,
    known: f64,
    refused: f64,
}

impl Default for BackupRust {
    fn default() -> Self {
        Self {
            state: QString::from("idle"),
            message: QString::default(),
            path: QString::default(),
            key_text: QString::default(),
            locked_by_phrase: false,
            files: 0.0,
            bytes: 0.0,
            contacts: 0.0,
            messages: 0.0,
            whole_files: 0.0,
            own_graph: false,
            added: 0.0,
            known: 0.0,
            refused: 0.0,
        }
    }
}

enum Done {
    Exported(FfiExported),
    Imported(FfiImported),
    Merged(FfiMerged),
}

fn local_path(text: &str) -> PathBuf {
    let path = text.trim();
    PathBuf::from(path.strip_prefix("file://").unwrap_or(path))
}

fn scope_of(name: &str) -> FfiExportScope {
    match name {
        "noFiles" => FfiExportScope::WithoutAttachments,
        "graph" => FfiExportScope::SocialGraph,
        _ => FfiExportScope::Everything,
    }
}

fn scope_name(scope: &FfiExportScope) -> &'static str {
    match scope {
        FfiExportScope::Everything => "everything",
        FfiExportScope::WithoutAttachments => "noFiles",
        FfiExportScope::SocialGraph => "graph",
    }
}

fn unlock(by_key: bool, secret: &QString) -> FfiArchiveUnlock {
    let secret = secret.to_string();
    if by_key {
        FfiArchiveUnlock::Key { key_text: secret.trim().to_owned() }
    } else {
        FfiArchiveUnlock::Passphrase { phrase: secret }
    }
}

/// Отказ ядра без служебных приставок: человеку нужна суть («фраза
/// не подходит»), а не то, каким слоем она сказана.
fn plain(reason: impl std::fmt::Display) -> String {
    let mut text = reason.to_string();
    for prefix in ["внутренняя ошибка: ", "ошибка хранилища: "] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest.to_owned();
        }
    }
    text
}

fn utf8(path: &Path) -> Result<String, String> {
    path.to_str().map(str::to_owned).ok_or_else(|| "путь не в UTF-8".to_owned())
}

/// Заводит аккаунт из архива: база и вложения ложатся рядом с остальными,
/// и только после удачного ввоза аккаунт вносится в реестр.
fn restore_account(archive: &Path, unlock: FfiArchiveUnlock, label: &str) -> Result<FfiImported, String> {
    let registry = account::registry()?;
    // Идентификатор даёт ядро: случайный и ни с чем не совпадающий.
    let id = registry.create_hidden().map_err(|e| e.to_string())?;
    let hex = account::to_hex(&id);
    let root = account::root();
    let (database, files) = (root.join(format!("{hex}.db")), root.join(format!("{hex}.files")));
    let imported = ratatosk_ffi::import_archive(utf8(archive)?, unlock, utf8(&database)?, utf8(&files)?)
        .map_err(plain)
        .and_then(|imported| registry.adopt(id, label.to_owned()).map(|_| imported).map_err(plain));
    if imported.is_err() {
        // Не ввезено — не оставлять полуфабрикат, который найдёт перебор
        // скрытых аккаунтов.
        let _ = std::fs::remove_file(&database);
        let _ = std::fs::remove_dir_all(&files);
    }
    imported
}

impl qobject::Backup {
    /// Запускает операцию на своём потоке; вторая, пока идёт первая,
    /// не начинается.
    fn run(mut self: Pin<&mut Self>, work: impl FnOnce() -> Result<Done, String> + Send + 'static) {
        if self.state.to_string() == "working" {
            return;
        }
        self.as_mut().set_state(QString::from("working"));
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let done = work();
            let _ = qt_thread.queue(move |backup| backup.finish(done));
        });
    }

    fn finish(mut self: Pin<&mut Self>, done: Result<Done, String>) {
        match done {
            Ok(Done::Exported(exported)) => {
                self.as_mut().set_path(QString::from(&exported.path));
                self.as_mut().set_key_text(QString::from(&exported.key_text));
                self.as_mut().set_locked_by_phrase(exported.locked_by_phrase);
                self.as_mut().set_files(exported.files as f64);
                self.as_mut().set_bytes(exported.bytes as f64);
                self.set_state(QString::from("exported"));
            }
            Ok(Done::Imported(imported)) => {
                self.as_mut().set_contacts(imported.contacts as f64);
                self.as_mut().set_messages(imported.messages as f64);
                self.as_mut().set_files(imported.files as f64);
                self.as_mut().set_whole_files(imported.whole_files as f64);
                self.as_mut().set_bytes(imported.bytes as f64);
                self.as_mut().accounts_changed();
                self.set_state(QString::from("imported"));
            }
            Ok(Done::Merged(merged)) => {
                self.as_mut().set_own_graph(merged.own_graph);
                self.as_mut().set_added(merged.added as f64);
                self.as_mut().set_known(merged.known as f64);
                self.as_mut().set_refused(merged.refused as f64);
                self.set_state(QString::from("merged"));
            }
            Err(reason) => {
                self.as_mut().set_message(QString::from(&reason));
                self.set_state(QString::from("failed"));
            }
        }
    }

    pub fn save_archive(self: Pin<&mut Self>, path: &QString, scope: &QString, phrase: &QString) {
        let destination = local_path(&path.to_string());
        let scope = scope_of(&scope.to_string());
        let phrase = Some(phrase.to_string()).filter(|phrase| !phrase.is_empty());
        self.run(move || {
            let core = account::core().ok_or("аккаунт не открыт")?;
            // Ядро и само откажет, но «файл уже есть» понятнее пересказа отказа.
            if destination.exists() {
                return Err("Такой файл уже есть — выберите другое имя.".to_owned());
            }
            if let Some(dir) = destination.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            core.client
                .export_history(utf8(&destination)?, scope, phrase)
                .map(Done::Exported)
                .map_err(plain)
        });
    }

    pub fn peek(&self, path: &QString) -> QString {
        let archive = local_path(&path.to_string());
        let peeked = utf8(&archive).and_then(|archive| ratatosk_ffi::peek_archive(archive).map_err(plain));
        QString::from(&match peeked {
            Ok(peek) => format!("{}\t{}", scope_name(&peek.scope), u8::from(peek.takes_passphrase)),
            Err(reason) => format!("!{reason}"),
        })
    }

    pub fn restore(self: Pin<&mut Self>, path: &QString, by_key: bool, secret: &QString, label: &QString) {
        let archive = local_path(&path.to_string());
        let unlock = unlock(by_key, secret);
        let label = label.to_string().trim().to_owned();
        self.run(move || restore_account(&archive, unlock, &label).map(Done::Imported));
    }

    pub fn merge(self: Pin<&mut Self>, path: &QString, by_key: bool, secret: &QString) {
        let archive = local_path(&path.to_string());
        let unlock = unlock(by_key, secret);
        self.run(move || {
            let core = account::core().ok_or("аккаунт не открыт")?;
            // Черновик — расшифрованная копия чужой базы: только в своём
            // каталоге, и стирается при любом исходе.
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_nanos());
            let scratch = account::root().join("cache").join(format!("merge-{stamp}"));
            std::fs::create_dir_all(&scratch).map_err(|e| e.to_string())?;
            let merged = utf8(&archive).and_then(|archive| {
                core.client.merge_contacts(archive, unlock, utf8(&scratch)?).map_err(plain)
            });
            let _ = std::fs::remove_dir_all(&scratch);
            merged.map(Done::Merged)
        });
    }

    pub fn clear(self: Pin<&mut Self>) {
        if self.state.to_string() != "working" {
            self.set_state(QString::from("idle"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn refusals_lose_their_layer_prefixes() {
        assert_eq!(plain("внутренняя ошибка: ошибка хранилища: фраза не подходит к этому архиву"), "фраза не подходит к этому архиву");
        assert_eq!(plain("внутренняя ошибка: ключ не разобрался"), "ключ не разобрался");
        assert_eq!(plain("просто отказ"), "просто отказ");
    }
}
