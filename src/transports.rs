//! Ступени доставки: локальная сеть, Tor, почта, Bluetooth — включены ли,
//! готовы ли, и объявление своих адресов, когда ступень поднялась.
//!
//! Объект один на окно. Объявление адресов живёт здесь, а не на экране
//! настроек: Tor поднимается и тогда, когда настройки никто не открывал.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, lan_enabled, cxx_name = "lanEnabled")]
        #[qproperty(bool, lan_ready, cxx_name = "lanReady")]
        #[qproperty(bool, tor_enabled, cxx_name = "torEnabled")]
        #[qproperty(bool, tor_ready, cxx_name = "torReady")]
        // Доля подъёма Tor от 0 до 1; -1 — о подъёме ничего не известно.
        #[qproperty(f64, tor_fraction, cxx_name = "torFraction")]
        #[qproperty(QString, tor_blocked, cxx_name = "torBlocked")]
        #[qproperty(QString, onion)]
        #[qproperty(bool, mail_enabled, cxx_name = "mailEnabled")]
        #[qproperty(bool, mail_ready, cxx_name = "mailReady")]
        // off, none, connecting, ready, failed.
        #[qproperty(QString, mail_state, cxx_name = "mailState")]
        #[qproperty(QString, mail_detail, cxx_name = "mailDetail")]
        #[qproperty(QString, mail_address, cxx_name = "mailAddress")]
        #[qproperty(bool, mail_via_tor, cxx_name = "mailViaTor")]
        #[qproperty(f64, mailbox_used, cxx_name = "mailboxUsed")]
        #[qproperty(f64, mailbox_limit, cxx_name = "mailboxLimit")]
        #[qproperty(bool, mailbox_crowded, cxx_name = "mailboxCrowded")]
        // Настроен ли ящик, и его серверы — для окна правки.
        #[qproperty(bool, mail_configured, cxx_name = "mailConfigured")]
        #[qproperty(QString, imap_host, cxx_name = "imapHost")]
        #[qproperty(i32, imap_port, cxx_name = "imapPort")]
        #[qproperty(QString, smtp_host, cxx_name = "smtpHost")]
        #[qproperty(i32, smtp_port, cxx_name = "smtpPort")]
        #[qproperty(bool, bt_enabled, cxx_name = "btEnabled")]
        #[qproperty(bool, bt_ready, cxx_name = "btReady")]
        // Есть ли у ядра чем поднять эфир; нет — раздела не показываем.
        #[qproperty(bool, bt_has_radio, cxx_name = "btHasRadio")]
        // Пределы отдачи: сколько блоков в минуту одному и всем вместе.
        #[qproperty(i32, give_per_peer, cxx_name = "givePerPeer")]
        #[qproperty(i32, give_total, cxx_name = "giveTotal")]
        type Transports = super::TransportsRust;

        /// Почта не завелась или не вошла: текст для показа.
        #[qsignal]
        fn failed(self: Pin<&mut Transports>, reason: QString);

        /// Перечитывает состояние ступеней у ядра.
        #[qinvokable]
        fn refresh(self: Pin<&mut Transports>);

        /// Включает или выключает ступень: lan, onion, mail, bt.
        /// Пустая строка — принято, иначе текст отказа.
        #[qinvokable]
        #[cxx_name = "setEnabled"]
        fn set_enabled(self: Pin<&mut Transports>, transport: &QString, enabled: bool) -> QString;

        /// Задаёт почтовый ящик вручную. Пустой пароль при правке — прежний.
        #[qinvokable]
        #[cxx_name = "setMailAccount"]
        fn set_mail_account(
            self: Pin<&mut Transports>,
            address: &QString,
            password: &QString,
            imap_host: &QString,
            imap_port: i32,
            smtp_host: &QString,
            smtp_port: i32,
            via_tor: bool,
        ) -> QString;

        /// Заводит новый ящик на chatmail-сервере.
        #[qinvokable]
        #[cxx_name = "createMailAccount"]
        fn create_mail_account(self: Pin<&mut Transports>, url: &QString, via_tor: bool) -> QString;

        #[qinvokable]
        #[cxx_name = "setGivingLimits"]
        fn set_giving_limits(self: Pin<&mut Transports>, per_peer: i32, total: i32) -> QString;

        #[qinvokable]
        #[cxx_name = "clearMailAccount"]
        fn clear_mail_account(self: Pin<&mut Transports>) -> QString;
    }

    impl cxx_qt::Threading for Transports {}
    impl cxx_qt::Initialize for Transports {}
}

use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use ratatosk_ffi::{FfiEvent, FfiMailState, FfiTransport};

use crate::account;

pub struct TransportsRust {
    lan_enabled: bool,
    lan_ready: bool,
    tor_enabled: bool,
    tor_ready: bool,
    tor_fraction: f64,
    tor_blocked: QString,
    onion: QString,
    mail_enabled: bool,
    mail_ready: bool,
    mail_state: QString,
    mail_detail: QString,
    mail_address: QString,
    mail_via_tor: bool,
    mailbox_used: f64,
    mailbox_limit: f64,
    mailbox_crowded: bool,
    mail_configured: bool,
    imap_host: QString,
    imap_port: i32,
    smtp_host: QString,
    smtp_port: i32,
    bt_enabled: bool,
    bt_ready: bool,
    bt_has_radio: bool,
    give_per_peer: i32,
    give_total: i32,
    /// Onion-адрес уже объявлен в карточке: второй раз за сеанс не нужно.
    announced_onion: bool,
}

impl Default for TransportsRust {
    fn default() -> Self {
        Self {
            lan_enabled: false,
            lan_ready: false,
            tor_enabled: false,
            tor_ready: false,
            tor_fraction: -1.0,
            tor_blocked: QString::default(),
            onion: QString::default(),
            mail_enabled: false,
            mail_ready: false,
            mail_state: QString::from("off"),
            mail_detail: QString::default(),
            mail_address: QString::default(),
            mail_via_tor: false,
            mailbox_used: 0.0,
            mailbox_limit: 0.0,
            mailbox_crowded: false,
            mail_configured: false,
            imap_host: QString::default(),
            imap_port: 0,
            smtp_host: QString::default(),
            smtp_port: 0,
            bt_enabled: false,
            bt_ready: false,
            bt_has_radio: false,
            give_per_peer: 0,
            give_total: 0,
            announced_onion: false,
        }
    }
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

fn transport(name: &str) -> Option<FfiTransport> {
    match name {
        "lan" => Some(FfiTransport::Lan),
        "onion" => Some(FfiTransport::Onion),
        "mail" => Some(FfiTransport::Mail),
        "bt" => Some(FfiTransport::Bt),
        "ygg" => Some(FfiTransport::Ygg),
        _ => None,
    }
}

fn port(value: i32) -> Option<u16> {
    u16::try_from(value).ok().filter(|port| *port > 0)
}

impl cxx_qt::Initialize for qobject::Transports {
    fn initialize(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| match event {
            FfiEvent::TorStatus { fraction, blocked, .. } => {
                let (fraction, blocked) = (f64::from(*fraction), blocked.clone().unwrap_or_default());
                qt_thread.queue(move |transports| transports.tor_moved(fraction, blocked)).is_ok()
            }
            FfiEvent::MailAccountReady { address } => {
                let address = address.clone();
                qt_thread.queue(move |transports| transports.mail_made(address)).is_ok()
            }
            FfiEvent::MailAccountFailed { reason } | FfiEvent::MailLoginFailed { reason } => {
                let reason = QString::from(reason);
                qt_thread
                    .queue(move |mut transports| {
                        transports.as_mut().refresh();
                        transports.failed(reason);
                    })
                    .is_ok()
            }
            FfiEvent::MailLimits { .. } => qt_thread.queue(|transports| transports.refresh()).is_ok(),
            _ => true,
        });
    }
}

impl qobject::Transports {
    pub fn refresh(mut self: Pin<&mut Self>) {
        let Some(core) = account::core() else {
            // Аккаунт закрыт: прежнее состояние другому аккаунту не годится,
            // и объявленный адрес — тоже.
            *self.as_mut().rust_mut() = TransportsRust::default();
            return self.notify_all();
        };
        let client = &core.client;
        let enabled = |transport| client.transport_enabled(transport).unwrap_or(false);
        let ready = |transport| client.transport_ready(transport).unwrap_or(false);

        self.as_mut().set_lan_enabled(enabled(FfiTransport::Lan));
        self.as_mut().set_lan_ready(ready(FfiTransport::Lan));
        self.as_mut().set_tor_enabled(enabled(FfiTransport::Onion));
        self.as_mut().set_tor_ready(ready(FfiTransport::Onion));
        self.as_mut().set_mail_enabled(enabled(FfiTransport::Mail));
        self.as_mut().set_mail_ready(ready(FfiTransport::Mail));
        self.as_mut().set_bt_enabled(enabled(FfiTransport::Bt));
        self.as_mut().set_bt_ready(ready(FfiTransport::Bt));
        self.as_mut().set_bt_has_radio(client.bluetooth().has_radio());

        if let Ok(tor) = client.tor_status() {
            self.as_mut().set_tor_fraction(tor.as_ref().map_or(-1.0, |tor| f64::from(tor.fraction)));
            let blocked = tor.and_then(|tor| tor.blocked).unwrap_or_default();
            self.as_mut().set_tor_blocked(QString::from(&blocked));
        }
        if let Ok(card) = client.my_addresses() {
            self.as_mut().set_onion(QString::from(&card.onion));
        }
        if let Ok(mail) = client.mail_status() {
            let state = match mail.state {
                FfiMailState::Off => "off",
                FfiMailState::NoAccount => "none",
                FfiMailState::Connecting => "connecting",
                FfiMailState::Ready => "ready",
                FfiMailState::Failed => "failed",
            };
            self.as_mut().set_mail_state(QString::from(state));
            self.as_mut().set_mail_detail(QString::from(&mail.detail.unwrap_or_default()));
            self.as_mut().set_mail_address(QString::from(&mail.address.unwrap_or_default()));
            self.as_mut().set_mail_via_tor(mail.via_tor);
            self.as_mut().set_mailbox_used(mail.mailbox_used_bytes.unwrap_or(0) as f64);
            self.as_mut().set_mailbox_limit(mail.mailbox_limit_bytes.unwrap_or(0) as f64);
            self.as_mut().set_mailbox_crowded(mail.mailbox_crowded);
        }
        if let Ok(limits) = client.giving_limits() {
            self.as_mut().set_give_per_peer(i32::try_from(limits.per_peer).unwrap_or(i32::MAX));
            self.as_mut().set_give_total(i32::try_from(limits.total).unwrap_or(i32::MAX));
        }
        // Пароль ящика в окно не отдаётся: показывать его негде и незачем.
        let account = client.mail_account().ok().flatten();
        self.as_mut().set_mail_configured(account.is_some());
        self.as_mut().set_imap_host(QString::from(&account.as_ref().map(|a| a.imap_host.clone()).unwrap_or_default()));
        self.as_mut().set_imap_port(account.as_ref().map_or(0, |a| i32::from(a.imap_port)));
        self.as_mut().set_smtp_host(QString::from(&account.as_ref().map(|a| a.smtp_host.clone()).unwrap_or_default()));
        self.as_mut().set_smtp_port(account.as_ref().map_or(0, |a| i32::from(a.smtp_port)));
    }

    /// После сброса к умолчаниям окно должно узнать обо всех полях.
    fn notify_all(mut self: Pin<&mut Self>) {
        self.as_mut().lan_enabled_changed();
        self.as_mut().lan_ready_changed();
        self.as_mut().tor_enabled_changed();
        self.as_mut().tor_ready_changed();
        self.as_mut().tor_fraction_changed();
        self.as_mut().tor_blocked_changed();
        self.as_mut().onion_changed();
        self.as_mut().mail_enabled_changed();
        self.as_mut().mail_ready_changed();
        self.as_mut().mail_state_changed();
        self.as_mut().mail_detail_changed();
        self.as_mut().mail_address_changed();
        self.as_mut().mail_via_tor_changed();
        self.as_mut().mailbox_used_changed();
        self.as_mut().mailbox_limit_changed();
        self.as_mut().mailbox_crowded_changed();
        self.as_mut().mail_configured_changed();
        self.as_mut().imap_host_changed();
        self.as_mut().imap_port_changed();
        self.as_mut().smtp_host_changed();
        self.as_mut().smtp_port_changed();
        self.as_mut().bt_enabled_changed();
        self.as_mut().bt_ready_changed();
        self.as_mut().bt_has_radio_changed();
        self.as_mut().give_per_peer_changed();
        self.as_mut().give_total_changed();
    }

    /// Tor сообщил о ходе подъёма. Поднялся — объявляем onion-адрес
    /// в карточке: без этого собеседники не узнают, куда звонить.
    fn tor_moved(mut self: Pin<&mut Self>, fraction: f64, blocked: String) {
        self.as_mut().set_tor_fraction(fraction);
        self.as_mut().set_tor_blocked(QString::from(&blocked));
        if fraction < 1.0 || self.announced_onion {
            return;
        }
        let Some(core) = account::core() else { return };
        let Ok(card) = core.client.my_addresses() else { return };
        if !card.onion.is_empty() && core.client.transport_enabled(FfiTransport::Onion).unwrap_or(false) {
            // `None` — «почтовый адрес не трогать».
            if core.client.announce_addresses(Some(card.onion), None).is_ok() {
                self.as_mut().rust_mut().announced_onion = true;
            }
        }
        self.refresh();
    }

    /// Сервер завёл ящик: включаем ступень и объявляем адрес.
    fn mail_made(self: Pin<&mut Self>, address: String) {
        if let Some(core) = account::core() {
            let _ = core.client.set_transport_enabled(FfiTransport::Mail, true);
            // `None` — «onion-адрес не трогать».
            let _ = core.client.announce_addresses(None, Some(address));
        }
        self.refresh();
    }

    pub fn set_enabled(mut self: Pin<&mut Self>, name: &QString, enabled: bool) -> QString {
        let (Some(core), Some(transport)) = (account::core(), transport(&name.to_string())) else {
            return closed();
        };
        let result = core.client.set_transport_enabled(transport, enabled);
        // Команда принята, но исполнится не сразу: чтение состояния прямо
        // сейчас вернуло бы прежнее. Показываем то, о чём просили; окно
        // перечитывает состояние само и поправит, если ядро решит иначе.
        if result.is_ok() {
            match transport {
                FfiTransport::Lan => self.as_mut().set_lan_enabled(enabled),
                FfiTransport::Onion => self.as_mut().set_tor_enabled(enabled),
                FfiTransport::Mail => self.as_mut().set_mail_enabled(enabled),
                FfiTransport::Bt => self.as_mut().set_bt_enabled(enabled),
                #[allow(unreachable_patterns)]
                _ => self.as_mut().refresh(),
            }
        }
        verdict(result)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_mail_account(
        self: Pin<&mut Self>,
        address: &QString,
        password: &QString,
        imap_host: &QString,
        imap_port: i32,
        smtp_host: &QString,
        smtp_port: i32,
        via_tor: bool,
    ) -> QString {
        let Some(core) = account::core() else { return closed() };
        let (Some(imap_port), Some(smtp_port)) = (port(imap_port), port(smtp_port)) else {
            return QString::from("Порт — число от 1 до 65535");
        };
        // Правка без нового пароля оставляет прежний: он есть только у ядра.
        let mut password = password.to_string();
        if password.is_empty() {
            password = core.client.mail_account().ok().flatten().map(|a| a.password).unwrap_or_default();
        }
        let done = core.client.set_mail_account(
            address.to_string().trim().to_owned(),
            password,
            imap_host.to_string().trim().to_owned(),
            imap_port,
            smtp_host.to_string().trim().to_owned(),
            smtp_port,
            via_tor,
        );
        if done.is_ok() {
            let _ = core.client.network_changed();
        }
        self.refresh();
        verdict(done)
    }

    pub fn create_mail_account(self: Pin<&mut Self>, url: &QString, via_tor: bool) -> QString {
        let Some(core) = account::core() else { return closed() };
        if via_tor && !core.client.transport_enabled(FfiTransport::Onion).unwrap_or(false) {
            return QString::from("Чтобы завести ящик через Tor, сначала включите Tor");
        }
        let done = core.client.create_mail_account(url.to_string().trim().to_owned(), via_tor);
        if done.is_ok() {
            let _ = core.client.network_changed();
        }
        self.refresh();
        verdict(done)
    }

    pub fn set_giving_limits(self: Pin<&mut Self>, per_peer: i32, total: i32) -> QString {
        let Some(core) = account::core() else { return closed() };
        let (Ok(per_peer), Ok(total)) = (u32::try_from(per_peer), u32::try_from(total)) else {
            return QString::from("Предел — неотрицательное число");
        };
        let done = verdict(core.client.set_giving_limits(ratatosk_ffi::FfiGivingLimits { per_peer, total }));
        self.refresh();
        done
    }

    pub fn clear_mail_account(self: Pin<&mut Self>) -> QString {
        let Some(core) = account::core() else { return closed() };
        let done = verdict(core.client.clear_mail_account());
        self.refresh();
        done
    }
}
