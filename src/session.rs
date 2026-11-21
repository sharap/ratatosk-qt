//! То, что экрану нужно знать об аккаунте целиком: кто я и открылся ли.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(QString, fingerprint)]
        #[qproperty(QString, contact_uri, cxx_name = "contactUri")]
        #[qproperty(QString, error)]
        // Предупреждение ядра о локальной сети: она у пробы включена всегда.
        #[qproperty(QString, lan_notice, cxx_name = "lanNotice")]
        // Снимок окна в файл и выход — чтобы проверить вёрстку без экрана
        // (`RATATOSK_QT_SHOT`, ширина — `RATATOSK_QT_WIDTH`). С `RATATOSK_QT_SAY`
        // перед снимком уходит сообщение: на снимке оно есть, только если
        // событие ядра дошло до модели.
        #[qproperty(QString, shot_path, cxx_name = "shotPath")]
        #[qproperty(QString, shot_say, cxx_name = "shotSay")]
        #[qproperty(i32, shot_width, cxx_name = "shotWidth")]
        // Замер плавности (`RATATOSK_QT_BENCH=1`): окно само прокручивает
        // первый чат и печатает время кадров.
        #[qproperty(bool, bench)]
        type Session = super::SessionRust;

        /// Добавляет контакт по ссылке. Пустая строка — получилось,
        /// иначе текст отказа.
        #[qinvokable]
        #[cxx_name = "addContact"]
        fn add_contact(self: &Session, uri: &QString) -> QString;

        /// Печатает строку в stderr: `console.log` на части систем уходит
        /// в журнал.
        #[qinvokable]
        fn report(self: &Session, line: &QString);

        /// Показывает или прячет экранную клавиатуру Phosh. В других
        /// окружениях ничего не делает.
        #[qinvokable]
        fn keyboard(self: &Session, visible: bool);
    }
}

use cxx_qt_lib::QString;

use crate::account;

pub struct SessionRust {
    fingerprint: QString,
    contact_uri: QString,
    error: QString,
    lan_notice: QString,
    shot_path: QString,
    shot_say: QString,
    shot_width: i32,
    bench: bool,
}

impl Default for SessionRust {
    fn default() -> Self {
        let (fingerprint, contact_uri, error) = match account::core() {
            Some(core) => (core.client.fingerprint(), core.client.my_contact_uri(), String::new()),
            None => (
                String::new(),
                String::new(),
                account::open_error().unwrap_or_else(|| "аккаунт не открыт".to_owned()),
            ),
        };
        let env = |name: &str| std::env::var(name).unwrap_or_default();
        Self {
            fingerprint: QString::from(&fingerprint),
            contact_uri: QString::from(&contact_uri),
            error: QString::from(&error),
            lan_notice: QString::from(&ratatosk_ffi::lan_warning()),
            shot_path: QString::from(&env("RATATOSK_QT_SHOT")),
            shot_say: QString::from(&env("RATATOSK_QT_SAY")),
            shot_width: env("RATATOSK_QT_WIDTH").parse().unwrap_or(0),
            bench: !env("RATATOSK_QT_BENCH").is_empty(),
        }
    }
}

impl qobject::Session {
    pub fn keyboard(&self, visible: bool) {
        crate::osk::set_visible(visible);
    }

    pub fn report(&self, line: &QString) {
        eprintln!("{line}");
    }

    pub fn add_contact(&self, uri: &QString) -> QString {
        let Some(core) = account::core() else {
            return QString::from("аккаунт не открыт");
        };
        // По ссылке, не при встрече: контакт остаётся несверенным (§4.2).
        match core.client.add_contact(uri.to_string().trim().to_owned(), false) {
            Ok(()) => QString::default(),
            Err(error) => QString::from(&error.to_string()),
        }
    }
}
