//! Вход в приложение и то, что экрану нужно знать об аккаунте целиком:
//! кто выбран, открылся ли, чем его открывать.
//!
//! Открытие идёт на своём потоке: с PIN ключ выводится Argon2id, а это
//! секунды, и окно на это время застывать не должно.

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
        // Аккаунт открыт, можно показывать переписку.
        #[qproperty(bool, ready)]
        // Идёт открытие или поиск скрытого аккаунта.
        #[qproperty(bool, opening)]
        // Выбранный на экране входа аккаунт; пусто — никто не выбран.
        #[qproperty(QString, selected_id, cxx_name = "selectedId")]
        #[qproperty(QString, selected_label, cxx_name = "selectedLabel")]
        // Тихая попытка открыть не удалась — нужен PIN. Пока `false`,
        // спрашивать нечего: у аккаунта без PIN поле было бы вопросом
        // о том, чего нет.
        #[qproperty(bool, pin_required, cxx_name = "pinRequired")]
        // Открыт второй экран телефона, а не полный клиент: своей базы
        // и ключей нет, всё показанное приехало с телефона.
        #[qproperty(bool, companion)]
        // Телефон на связи. Пока нет — показано то, что приехало раньше.
        #[qproperty(bool, linked)]
        // Как телефону найти этот экран, если он не находит его сам: порт
        // и ключ вводят на телефоне руками.
        #[qproperty(i32, endpoint_port, cxx_name = "endpointPort")]
        #[qproperty(QString, endpoint_key, cxx_name = "endpointKey")]
        // Хранится ли снимок переписки второго экрана на диске.
        #[qproperty(bool, companion_cache, cxx_name = "companionCache")]
        // Есть ли системное хранилище секретов: без него аккаунт к этому
        // компьютеру не привязать.
        #[qproperty(bool, secret_store, cxx_name = "secretStore")]
        // Открытый аккаунт привязан к этому компьютеру: его архив
        // восстановится только здесь.
        #[qproperty(bool, device_bound, cxx_name = "deviceBound")]
        #[qproperty(QString, fingerprint)]
        #[qproperty(QString, contact_uri, cxx_name = "contactUri")]
        // Имя, под которым меня видят другие, и моё фото.
        #[qproperty(QString, display_name, cxx_name = "displayName")]
        #[qproperty(QString, avatar)]
        #[qproperty(QString, error)]
        // Тексты ядра, которые клиент обязан показать дословно.
        #[qproperty(QString, notices)]
        #[qproperty(QString, no_pin_warning, cxx_name = "noPinWarning")]
        // Что ядро велит сказать до правки, удаления, отзыва, пересылки
        // и про статус «ждёт собеседника».
        #[qproperty(QString, edit_notice, cxx_name = "editNotice")]
        #[qproperty(QString, deletion_notice, cxx_name = "deletionNotice")]
        #[qproperty(QString, retraction_notice, cxx_name = "retractionNotice")]
        #[qproperty(QString, forward_notice, cxx_name = "forwardNotice")]
        #[qproperty(QString, waiting_notice, cxx_name = "waitingNotice")]
        #[qproperty(QString, revocation_notice, cxx_name = "revocationNotice")]
        #[qproperty(QString, eviction_notice, cxx_name = "evictionNotice")]
        #[qproperty(QString, leave_notice, cxx_name = "leaveNotice")]
        #[qproperty(QString, owner_leave_notice, cxx_name = "ownerLeaveNotice")]
        #[qproperty(QString, group_join_notice, cxx_name = "groupJoinNotice")]
        #[qproperty(i32, max_group_title, cxx_name = "maxGroupTitle")]
        // Предупреждение ядра о локальной сети: она пока включена всегда.
        #[qproperty(QString, lan_notice, cxx_name = "lanNotice")]
        // Растёт при каждой записи настройки: привязки в окне, которые
        // читают `pref`, по нему пересчитываются.
        #[qproperty(i32, prefs_rev, cxx_name = "prefsRev")]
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
        // Сколько миллисекунд длится проход в одну сторону: число больше 1
        // в `RATATOSK_QT_BENCH`, иначе 5000.
        #[qproperty(i32, bench_ms, cxx_name = "benchMs")]
        type Session = super::SessionRust;

        /// Ядро отвергло команду: показать обязательно — молчание после
        /// нажатия человек прочтёт как поломку.
        #[qsignal]
        fn refused(self: Pin<&mut Session>, reason: QString);

        /// Текст ядра, который клиент обязан показать дословно.
        #[qsignal]
        fn told(self: Pin<&mut Session>, text: QString);

        /// Список аккаунтов изменился: завели или стёрли.
        #[qsignal]
        #[cxx_name = "accountsChanged"]
        fn accounts_changed(self: Pin<&mut Session>);

        /// Выбирает аккаунт на экране входа и пробует открыть его без PIN.
        #[qinvokable]
        fn select(self: Pin<&mut Session>, id: &QString, label: &QString);

        /// Снимает выбор: назад к списку аккаунтов.
        #[qinvokable]
        fn deselect(self: Pin<&mut Session>);

        /// Открывает выбранный аккаунт этим PIN.
        #[qinvokable]
        fn unlock(self: Pin<&mut Session>, pin: &QString);

        /// Заводит аккаунт и открывает его. Пустой PIN — без PIN.
        ///
        /// `bind` — открывать базу ещё и секретом устройства: 32 случайных
        /// байта в хранилище ОС. Файл базы без этой машины тогда не
        /// открывается; но и потеря хранилища — потеря переписки.
        /// Выбирается один раз, при создании.
        #[qinvokable]
        fn create(self: Pin<&mut Session>, label: &QString, name: &QString, pin: &QString, bind: bool);

        /// Ищет скрытый аккаунт по PIN и открывает его.
        #[qinvokable]
        #[cxx_name = "findHidden"]
        fn find_hidden(self: Pin<&mut Session>, pin: &QString);

        /// Подключает этот компьютер вторым экраном по ссылке сопряжения.
        /// `remember` — запомнить сопряжение и хранить снимок переписки;
        /// `port` 0 — порт выберет система; `tor` — поднять свой onion.
        #[qinvokable]
        #[cxx_name = "linkCompanion"]
        fn link_companion(self: Pin<&mut Session>, uri: &QString, remember: bool, port: i32, peer: &QString, tor: bool);

        /// Открывает сохранённое сопряжение: ссылка — из хранилища секретов.
        #[qinvokable]
        #[cxx_name = "openPairing"]
        fn open_pairing(self: Pin<&mut Session>, device_id: &QString);

        /// Забывает сопряжение: запись, ссылку и снимок переписки.
        #[qinvokable]
        #[cxx_name = "removePairing"]
        fn remove_pairing(self: Pin<&mut Session>, device_id: &QString);

        /// Включает или выключает снимок переписки второго экрана.
        /// Пустая строка — получилось, иначе текст отказа.
        #[qinvokable]
        #[cxx_name = "switchCompanionCache"]
        fn switch_companion_cache(self: Pin<&mut Session>, enabled: bool) -> QString;

        /// Закрывает открытый аккаунт: назад к экрану входа.
        #[qinvokable]
        fn logout(self: Pin<&mut Session>);

        /// Стирает аккаунт. Пустая строка — получилось, иначе текст отказа.
        #[qinvokable]
        fn wipe(self: Pin<&mut Session>, id: &QString) -> QString;

        /// Настройка приложения по ключу; `fallback` — если её не задавали.
        #[qinvokable]
        fn pref(self: &Session, key: &QString, fallback: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "setPref"]
        fn set_pref(self: Pin<&mut Session>, key: &QString, value: &QString);

        /// Меняет имя, под которым меня видят. Другим оно станет видно
        /// после следующего открытия аккаунта.
        #[qinvokable]
        #[cxx_name = "setName"]
        fn set_name(self: Pin<&mut Session>, name: &QString);

        /// Ставит своё фото из файла, подготовленного окном; пустой путь
        /// убирает фото. Пустая строка в ответ — принято.
        #[qinvokable]
        #[cxx_name = "setAvatarFile"]
        fn set_avatar_file(self: Pin<&mut Session>, path: &QString) -> QString;

        /// QR-код текста: строки из «1» (тёмная клетка) и «0». Пустая
        /// строка — текст в код не поместился.
        #[qinvokable]
        fn qr(self: &Session, text: &QString) -> QString;

        /// Путь временного файла в каталоге приложения — окну, чтобы было
        /// куда сохранить подготовленную картинку.
        #[qinvokable]
        #[cxx_name = "tempFile"]
        fn temp_file(self: &Session, name: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "createGroup"]
        fn create_group(self: &Session, title: &QString) -> QString;

        /// Добавляет в контакты человека с карточки в сообщении.
        #[qinvokable]
        #[cxx_name = "addSharedContact"]
        fn add_shared_contact(self: &Session, msg_id: &QString) -> QString;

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

    impl cxx_qt::Threading for Session {}
    impl cxx_qt::Initialize for Session {}
}

use std::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;

use ratatosk_ffi::companion::FfiCompanionEvent;
use ratatosk_ffi::FfiEvent;

use crate::{account, avatars, data, pairings, prefs, secrets};

/// Имя скрытого аккаунта на экране: своего у него нет — он вне реестра.
const HIDDEN_LABEL: &str = "Скрытый аккаунт";

pub struct SessionRust {
    ready: bool,
    opening: bool,
    selected_id: QString,
    selected_label: QString,
    pin_required: bool,
    companion: bool,
    linked: bool,
    endpoint_port: i32,
    endpoint_key: QString,
    companion_cache: bool,
    secret_store: bool,
    device_bound: bool,
    fingerprint: QString,
    contact_uri: QString,
    display_name: QString,
    avatar: QString,
    error: QString,
    notices: QString,
    no_pin_warning: QString,
    edit_notice: QString,
    deletion_notice: QString,
    retraction_notice: QString,
    forward_notice: QString,
    waiting_notice: QString,
    revocation_notice: QString,
    eviction_notice: QString,
    leave_notice: QString,
    owner_leave_notice: QString,
    group_join_notice: QString,
    max_group_title: i32,
    lan_notice: QString,
    prefs_rev: i32,
    shot_path: QString,
    shot_say: QString,
    shot_width: i32,
    bench: bool,
    bench_ms: i32,
}

impl Default for SessionRust {
    fn default() -> Self {
        let env = |name: &str| std::env::var(name).unwrap_or_default();
        Self {
            ready: false,
            opening: false,
            selected_id: QString::default(),
            selected_label: QString::default(),
            pin_required: false,
            companion: false,
            linked: false,
            endpoint_port: 0,
            endpoint_key: QString::default(),
            companion_cache: false,
            secret_store: false,
            device_bound: false,
            fingerprint: QString::default(),
            contact_uri: QString::default(),
            display_name: QString::default(),
            avatar: QString::default(),
            error: QString::from(&account::registry().err().unwrap_or_default()),
            notices: QString::from(&ratatosk_ffi::honest_notices().join("\n\n")),
            no_pin_warning: QString::from(&ratatosk_ffi::no_pin_warning()),
            edit_notice: QString::from(&ratatosk_ffi::edit_notice()),
            deletion_notice: QString::from(&ratatosk_ffi::deletion_notice()),
            retraction_notice: QString::from(&ratatosk_ffi::retraction_notice()),
            forward_notice: QString::from(&ratatosk_ffi::forward_notice()),
            waiting_notice: QString::from(&ratatosk_ffi::waiting_notice()),
            revocation_notice: QString::from(&ratatosk_ffi::revocation_notice()),
            eviction_notice: QString::from(&ratatosk_ffi::eviction_notice()),
            leave_notice: QString::from(&ratatosk_ffi::leave_notice()),
            owner_leave_notice: QString::from(&ratatosk_ffi::owner_leave_notice()),
            group_join_notice: QString::from(&ratatosk_ffi::group_join_notice()),
            max_group_title: ratatosk_ffi::max_group_title_chars() as i32,
            lan_notice: QString::from(&ratatosk_ffi::lan_warning()),
            prefs_rev: 0,
            shot_path: QString::from(&env("RATATOSK_QT_SHOT")),
            shot_say: QString::from(&env("RATATOSK_QT_SAY")),
            shot_width: env("RATATOSK_QT_WIDTH").parse().unwrap_or(0),
            bench: !env("RATATOSK_QT_BENCH").is_empty(),
            bench_ms: env("RATATOSK_QT_BENCH").parse().ok().filter(|ms| *ms > 1).unwrap_or(5000),
        }
    }
}

fn needs_pin_key(id: &str) -> String {
    format!("needs_pin.{id}")
}

fn bound_key(id: &str) -> String {
    format!("device_bound.{id}")
}

fn name_key(id: &str) -> String {
    format!("name.{id}")
}

impl cxx_qt::Initialize for qobject::Session {
    fn initialize(self: Pin<&mut Self>) {
        // Хранилище секретов может спросить пароль связки ключей — не на
        // потоке окна.
        let probe = self.qt_thread();
        std::thread::spawn(move || {
            let available = secrets::available();
            let _ = probe.queue(move |session| session.set_secret_store(available));
        });
        let links = self.qt_thread();
        crate::companion::subscribe(move |event| match event {
            FfiCompanionEvent::Linked => links.queue(|session| session.set_linked(true)).is_ok(),
            FfiCompanionEvent::Unlinked => links.queue(|session| session.set_linked(false)).is_ok(),
            FfiCompanionEvent::Revoked => links
                .queue(|mut session| {
                    session.as_mut().set_linked(false);
                    session.told(QString::from("Сопряжение отозвано на телефоне"));
                })
                .is_ok(),
            _ => true,
        });
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| match event {
            FfiEvent::OwnAvatarChanged => qt_thread.queue(|session| session.reload_avatar()).is_ok(),
            FfiEvent::CommandRefused { reason } => {
                let reason = QString::from(reason);
                qt_thread.queue(move |session| session.refused(reason)).is_ok()
            }
            FfiEvent::HonestNotice { text } => {
                let text = QString::from(text);
                qt_thread.queue(move |session| session.told(text)).is_ok()
            }
            _ => true,
        });
        // Тот, кого открывали в прошлый раз, — сразу: у аккаунта без PIN это
        // открывает переписку, у остальных просит PIN на его экране.
        // Единственный аккаунт выбирать тоже не из чего.
        let accounts = account::accounts();
        let last = prefs::get("last");
        let pick = accounts
            .iter()
            .find(|account| Some(account::to_hex(&account.id)) == last)
            .or(if accounts.len() == 1 { accounts.first() } else { None });
        if let Some(account) = pick {
            let id = QString::from(&account::to_hex(&account.id));
            self.select(&id, &QString::from(&account.label));
        } else if let Some(device_id) = last.filter(|id| pairings::get(id).is_some()) {
            // В прошлый раз был открыт второй экран — открываем его же.
            self.open_pairing(&QString::from(&device_id));
        }
    }
}

impl qobject::Session {
    pub fn select(mut self: Pin<&mut Self>, id: &QString, label: &QString) {
        self.as_mut().set_selected_id(id.clone());
        self.as_mut().set_selected_label(label.clone());
        self.as_mut().set_error(QString::default());
        // Подсказка избавляет от бессмысленного счёта Argon2id там, где PIN
        // уже спрашивали в прошлый раз.
        let hinted = prefs::get(&needs_pin_key(&id.to_string())).is_some();
        self.as_mut().set_pin_required(hinted);
        if !hinted {
            self.start_open(None, true);
        }
    }

    pub fn deselect(mut self: Pin<&mut Self>) {
        self.as_mut().set_selected_id(QString::default());
        self.as_mut().set_selected_label(QString::default());
        self.as_mut().set_pin_required(false);
        self.as_mut().set_error(QString::default());
    }

    pub fn unlock(self: Pin<&mut Self>, pin: &QString) {
        let pin = pin.to_string();
        self.start_open(if pin.is_empty() { None } else { Some(pin) }, false);
    }

    /// Открывает выбранный аккаунт на своём потоке.
    ///
    /// `silent` — попытка «а вдруг PIN не нужен»: её неудача — не ошибка,
    /// а ответ «спросить PIN», и говорить о ней человеку нечего.
    fn start_open(mut self: Pin<&mut Self>, pin: Option<String>, silent: bool) {
        let hex = self.selected_id.to_string();
        let Some(id) = account::from_hex(&hex).filter(|id| !id.is_empty()) else { return };
        if self.opening {
            return;
        }
        let label = self.selected_label.to_string();
        self.as_mut().set_opening(true);
        self.as_mut().set_error(QString::default());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let name = prefs::get(&name_key(&hex)).unwrap_or(label);
            let had_pin = pin.is_some();
            // Привязанному аккаунту нужен секрет устройства из хранилища ОС.
            let device_key = if prefs::get(&bound_key(&hex)).is_some() {
                match secrets::get(&format!("{}{hex}", secrets::DEVICE_KEY_PREFIX)) {
                    Some(secret) => Some(secret),
                    None => {
                        let reason = "Этот аккаунт привязан к этому компьютеру, но его секрет недоступен \
                                      в системной связке ключей"
                            .to_owned();
                        // Не «тихая» неудача: PIN тут ни при чём.
                        let _ = qt_thread.queue(move |session| session.opened(hex, had_pin, false, Err(reason)));
                        return;
                    }
                }
            } else {
                None
            };
            let result = account::open(&id, pin, device_key, name);
            let _ = qt_thread.queue(move |session| session.opened(hex, had_pin, silent, result));
        });
    }

    fn opened(mut self: Pin<&mut Self>, hex: String, had_pin: bool, silent: bool, result: Result<(), String>) {
        self.as_mut().set_opening(false);
        // Пока открывали, человек мог уйти с экрана этого аккаунта.
        let still_wanted = self.selected_id.to_string() == hex;
        match result {
            Ok(()) if !still_wanted => account::close(),
            Ok(()) => {
                prefs::set("last", Some(&hex));
                // Открылся без PIN — в следующий раз и спрашивать не будем.
                prefs::set(&needs_pin_key(&hex), had_pin.then_some("1"));
                if let Some(core) = account::core() {
                    self.as_mut().set_fingerprint(QString::from(&core.client.fingerprint()));
                    self.as_mut().set_contact_uri(QString::from(&core.client.my_contact_uri()));
                }
                self.as_mut().set_device_bound(prefs::get(&bound_key(&hex)).is_some());
                let name = prefs::get(&name_key(&hex)).unwrap_or_else(|| self.selected_label.to_string());
                self.as_mut().set_display_name(QString::from(&name));
                self.as_mut().reload_avatar();
                self.as_mut().set_pin_required(false);
                self.as_mut().set_ready(true);
            }
            Err(_) if !still_wanted => {}
            Err(_) if silent => {
                // Не подошло — значит PIN всё-таки есть. Это не ошибка.
                prefs::set(&needs_pin_key(&hex), Some("1"));
                self.as_mut().set_pin_required(true);
            }
            Err(error) => {
                let error = if error.trim().is_empty() { "Не удалось открыть аккаунт".to_owned() } else { error };
                self.as_mut().set_error(QString::from(&error));
            }
        }
    }

    pub fn create(mut self: Pin<&mut Self>, label: &QString, name: &QString, pin: &QString, bind: bool) {
        if self.opening {
            return;
        }
        let account = match account::create(label.to_string().trim().to_owned()) {
            Ok(account) => account,
            Err(error) => {
                let error = format!("Не удалось создать аккаунт: {error}");
                return self.set_error(QString::from(&error));
            }
        };
        let hex = account::to_hex(&account.id);
        if bind {
            // Сначала сохранить, потом открыть: база, заведённая ключом,
            // который не удалось записать, не откроется больше никогда.
            let stored = secrets::random(32)
                .is_some_and(|secret| secrets::put(&format!("{}{hex}", secrets::DEVICE_KEY_PREFIX), &secret));
            if !stored {
                let _ = account::wipe(&account.id);
                return self.set_error(QString::from(
                    "Не удалось создать аккаунт: системное хранилище секретов недоступно",
                ));
            }
            prefs::set(&bound_key(&hex), Some("1"));
        }
        prefs::set(&name_key(&hex), Some(name.to_string().trim()));
        self.as_mut().accounts_changed();
        self.as_mut().set_selected_id(QString::from(&hex));
        self.as_mut().set_selected_label(QString::from(&account.label));
        self.as_mut().set_pin_required(false);
        let pin = pin.to_string();
        self.start_open(if pin.is_empty() { None } else { Some(pin) }, false);
    }

    pub fn find_hidden(mut self: Pin<&mut Self>, pin: &QString) {
        if self.opening {
            return;
        }
        let pin = pin.to_string();
        self.as_mut().set_opening(true);
        self.as_mut().set_error(QString::default());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let found = account::find_hidden(pin.clone());
            let _ = qt_thread.queue(move |mut session| {
                session.as_mut().set_opening(false);
                match found {
                    Ok(Some(id)) => {
                        // Найденный открывается тем же PIN — второй раз не спрашиваем.
                        session.as_mut().set_selected_id(QString::from(&account::to_hex(&id)));
                        session.as_mut().set_selected_label(QString::from(HIDDEN_LABEL));
                        session.as_mut().set_pin_required(true);
                        session.start_open(Some(pin), false);
                    }
                    Ok(None) => session.set_error(QString::from("С таким PIN скрытого аккаунта нет")),
                    Err(error) => session.set_error(QString::from(&error)),
                }
            });
        });
    }

    pub fn link_companion(self: Pin<&mut Self>, uri: &QString, remember: bool, port: i32, peer: &QString, tor: bool) {
        let port = u16::try_from(port).unwrap_or(0);
        let peer = Some(peer.to_string().trim().to_owned()).filter(|peer| !peer.is_empty());
        self.start_companion(uri.to_string().trim().to_owned(), None, remember, port, peer, tor);
    }

    pub fn open_pairing(mut self: Pin<&mut Self>, device_id: &QString) {
        let device_id = device_id.to_string();
        let Some(pairing) = pairings::get(&device_id) else { return };
        self.as_mut().set_selected_id(QString::from(&device_id));
        self.as_mut().set_selected_label(QString::from(&pairing.phone_name));
        self.as_mut().set_pin_required(false);
        // Чтение связки ключей может спросить пароль — не на потоке окна;
        // делает это тот же поток, что и подключение.
        self.start_companion(String::new(), Some(device_id), pairing.use_cache, 0, None, pairing.use_tor);
    }

    /// Подключает второй экран на своём потоке. `known` — идентификатор
    /// сохранённого сопряжения: тогда ссылка берётся из хранилища секретов.
    fn start_companion(
        mut self: Pin<&mut Self>,
        uri: String,
        known: Option<String>,
        remember: bool,
        port: u16,
        peer: Option<String>,
        tor: bool,
    ) {
        if self.opening {
            return;
        }
        self.as_mut().set_opening(true);
        self.as_mut().set_error(QString::default());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let opened = pairings::connect(uri, known, remember, port, peer, tor);
            let _ = qt_thread.queue(move |session| session.companion_opened(opened));
        });
    }

    fn companion_opened(mut self: Pin<&mut Self>, opened: Result<pairings::Connected, String>) {
        self.as_mut().set_opening(false);
        let connected = match opened {
            Ok(connected) => connected,
            Err(reason) => {
                // Не вышло — назад к списку, с объяснением.
                self.as_mut().set_selected_id(QString::default());
                self.as_mut().set_selected_label(QString::default());
                return self.set_error(QString::from(&reason));
            }
        };
        let companion = connected.companion;
        prefs::set("last", Some(&companion.id));
        self.as_mut().set_selected_id(QString::from(&companion.id));
        self.as_mut().set_selected_label(QString::from(&connected.phone_name));
        self.as_mut().set_display_name(QString::from(&connected.phone_name));
        self.as_mut().set_endpoint_port(i32::from(companion.handle.port()));
        self.as_mut().set_endpoint_key(QString::from(&account::to_hex(&companion.handle.desktop_ik())));
        self.as_mut().set_companion_cache(connected.cached);
        self.as_mut().set_linked(companion.linked());
        account::adopt_companion(companion);
        self.as_mut().set_companion(true);
        self.as_mut().accounts_changed();
        self.as_mut().reload_avatar();
        self.as_mut().set_ready(true);
    }

    pub fn remove_pairing(mut self: Pin<&mut Self>, device_id: &QString) {
        let device_id = device_id.to_string();
        // Открытое сопряжение сперва закрывается: стирать снимок из-под
        // живого ядра нельзя.
        if self.companion && self.selected_id.to_string() == device_id {
            self.as_mut().logout();
        }
        pairings::forget(&device_id);
        if prefs::get("last").as_deref() == Some(device_id.as_str()) {
            prefs::set("last", None);
        }
        self.accounts_changed();
    }

    pub fn switch_companion_cache(mut self: Pin<&mut Self>, enabled: bool) -> QString {
        let Some(companion) = account::companion() else { return QString::from("аккаунт не открыт") };
        match pairings::set_cache(&companion, enabled) {
            Ok(()) => {
                self.as_mut().set_companion_cache(enabled);
                self.accounts_changed();
                QString::default()
            }
            Err(reason) => QString::from(&reason),
        }
    }

    pub fn logout(mut self: Pin<&mut Self>) {
        // Сначала ядро, потом экран: по смене `ready` модели перечитывают
        // списки и должны увидеть уже закрытый аккаунт, а не прежние чаты.
        account::close();
        self.as_mut().set_ready(false);
        self.as_mut().set_fingerprint(QString::default());
        self.as_mut().set_contact_uri(QString::default());
        self.as_mut().set_display_name(QString::default());
        self.as_mut().set_avatar(QString::default());
        self.as_mut().set_device_bound(false);
        self.as_mut().set_companion(false);
        self.as_mut().set_linked(false);
        self.as_mut().set_endpoint_port(0);
        self.as_mut().set_endpoint_key(QString::default());
        self.as_mut().set_companion_cache(false);
        self.deselect();
    }

    pub fn wipe(mut self: Pin<&mut Self>, id: &QString) -> QString {
        let hex = id.to_string();
        let Some(id) = account::from_hex(&hex) else { return QString::from("неверный идентификатор") };
        if let Err(error) = account::wipe(&id) {
            return QString::from(&format!("Не удалось удалить аккаунт: {error}"));
        }
        prefs::set(&needs_pin_key(&hex), None);
        prefs::set(&name_key(&hex), None);
        for setting in ["lan_decided", "notify_name", "notify_text"] {
            prefs::set(&format!("{setting}.{hex}"), None);
        }
        // Секрет устройства без аккаунта — мусор в связке ключей.
        if prefs::get(&bound_key(&hex)).is_some() {
            secrets::delete(&format!("{}{hex}", secrets::DEVICE_KEY_PREFIX));
            prefs::set(&bound_key(&hex), None);
        }
        if prefs::get("last").as_deref() == Some(hex.as_str()) {
            prefs::set("last", None);
        }
        if self.selected_id.to_string() == hex {
            self.as_mut().deselect();
        }
        self.accounts_changed();
        QString::default()
    }

    pub fn pref(&self, key: &QString, fallback: &QString) -> QString {
        prefs::get(&key.to_string()).map_or_else(|| fallback.clone(), |value| QString::from(&value))
    }

    pub fn set_pref(mut self: Pin<&mut Self>, key: &QString, value: &QString) {
        prefs::set(&key.to_string(), Some(&value.to_string()));
        let rev = self.prefs_rev.wrapping_add(1);
        self.as_mut().set_prefs_rev(rev);
    }

    fn reload_avatar(self: Pin<&mut Self>) {
        let avatar = if data::open().is_some() { avatars::mine() } else { String::new() };
        self.set_avatar(QString::from(&avatar));
    }

    pub fn set_name(mut self: Pin<&mut Self>, name: &QString) {
        let name = name.to_string().trim().to_owned();
        let hex = self.selected_id.to_string();
        if name.is_empty() || hex.is_empty() {
            return;
        }
        // Ядро берёт имя при открытии аккаунта: до тех пор оно лежит здесь.
        prefs::set(&name_key(&hex), Some(&name));
        self.as_mut().set_display_name(QString::from(&name));
    }

    pub fn set_avatar_file(mut self: Pin<&mut Self>, path: &QString) -> QString {
        let path = path.to_string();
        let bytes = if path.is_empty() {
            None
        } else {
            match avatars::take_picked(&path) {
                Ok(bytes) => Some(bytes),
                Err(refusal) => return QString::from(&refusal),
            }
        };
        if let Err(error) = data::set_my_avatar(bytes) {
            return QString::from(&error);
        }
        avatars::forget_mine();
        self.as_mut().reload_avatar();
        // Команда ушла в очередь ядра: на медленной машине чтение сразу
        // после неё возвращает ещё прежнее лицо. Перечитываем, когда ядро
        // успело её исполнить, — и не полагаемся на то, что о своём фото
        // придёт событие.
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            for wait_ms in [300, 1000, 3000] {
                std::thread::sleep(std::time::Duration::from_millis(wait_ms));
                let reloaded = qt_thread.queue(|session| {
                    avatars::forget_mine();
                    session.reload_avatar();
                });
                if reloaded.is_err() {
                    break;
                }
            }
        });
        QString::default()
    }

    pub fn qr(&self, text: &QString) -> QString {
        QString::from(&qr_rows(&text.to_string()))
    }

    pub fn temp_file(&self, name: &QString) -> QString {
        let dir = account::root().join("cache");
        if let Err(error) = std::fs::create_dir_all(&dir) {
            eprintln!("каталог временных файлов не создался: {error}");
        }
        // Имя — только последний компонент: путь наружу собрать нельзя.
        let name = name.to_string();
        let name = name.rsplit(['/', '\\']).next().unwrap_or("file");
        QString::from(&*dir.join(name).to_string_lossy())
    }

    pub fn create_group(&self, title: &QString) -> QString {
        match data::create_group(title.to_string().trim().to_owned()) {
            Ok(()) => QString::default(),
            Err(error) => QString::from(&error),
        }
    }

    pub fn add_shared_contact(&self, msg_id: &QString) -> QString {
        let Some(msg_id) = account::from_hex(&msg_id.to_string()) else {
            return QString::from("аккаунт не открыт");
        };
        match data::add_shared_contact(msg_id) {
            Ok(()) => QString::default(),
            Err(error) => QString::from(&error),
        }
    }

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

/// Клетки QR-кода строками. Уровень исправления ошибок — средний, а если
/// текст с ним не помещается, то низший: длинная ссылка важнее запаса.
fn qr_rows(text: &str) -> String {
    use qrcode::{Color, EcLevel, QrCode};

    let Some(code) = [EcLevel::M, EcLevel::L]
        .into_iter()
        .find_map(|level| QrCode::with_error_correction_level(text.as_bytes(), level).ok())
    else {
        return String::new();
    };
    let width = code.width();
    code.to_colors()
        .chunks(width)
        .map(|row| row.iter().map(|cell| if *cell == Color::Dark { '1' } else { '0' }).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::qr_rows;

    #[test]
    fn qr_is_square_and_starts_with_a_finder_pattern() {
        let code = qr_rows("ratatosk:v0:EXAMPLE");
        let rows: Vec<&str> = code.lines().collect();
        assert!(rows.len() >= 21);
        assert!(rows.iter().all(|row| row.len() == rows.len()));
        // Угловая метка: семь тёмных клеток, затем светлая.
        assert!(rows[0].starts_with("11111110"));
        assert!(rows[1].starts_with("10000010"));
    }

    #[test]
    fn too_long_text_gives_no_code() {
        assert_eq!(qr_rows(&"x".repeat(5000)), "");
    }
}
