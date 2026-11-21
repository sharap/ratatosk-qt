//! Сопряжение второго экрана со стороны полного клиента (§13.4): список
//! сопряжённых устройств, заведение нового сопряжения и отзыв.
//!
//! Ссылка сопряжения приходит событием и живёт только здесь и только
//! до закрытия окна: ядро её не хранит и второй раз не покажет.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // Устройства строками с табуляцией: идентификатор, название, когда
        // сопряжено (мс), когда последний раз на связи (мс), 1 — на связи,
        // 1 — кэш стёрт за давностью, 1 — доступно и вне общей сети.
        #[qproperty(QString, devices)]
        // Идёт ли сопряжение: окно со ссылкой открыто.
        #[qproperty(bool, pending)]
        #[qproperty(QString, pending_label, cxx_name = "pendingLabel")]
        // Пусто — ссылка ещё готовится.
        #[qproperty(QString, pending_uri, cxx_name = "pendingUri")]
        #[qproperty(bool, pending_connected, cxx_name = "pendingConnected")]
        type Pairing = super::PairingRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut Pairing>);

        /// Заводит сопряжение; ссылка придёт в `pendingUri`. Пустая строка
        /// в ответ — принято, иначе текст отказа.
        #[qinvokable]
        fn start(self: Pin<&mut Pairing>, label: &QString) -> QString;

        /// Закрывает окно сопряжения. `revoke` — отменить его: запись без
        /// подключившегося устройства иначе остаётся в списке мёртвой.
        #[qinvokable]
        fn finish(self: Pin<&mut Pairing>, revoke: bool);

        /// Отзывает сопряжение: сессия рвётся немедленно.
        #[qinvokable]
        fn revoke(self: Pin<&mut Pairing>, device_id: &QString) -> QString;
    }

    impl cxx_qt::Threading for Pairing {}
    impl cxx_qt::Initialize for Pairing {}
}

use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use ratatosk_ffi::FfiEvent;

use crate::account;

#[derive(Default)]
pub struct PairingRust {
    devices: QString,
    pending: bool,
    pending_label: QString,
    pending_uri: QString,
    pending_connected: bool,
    /// Устройство идущего сопряжения — известно, когда пришла ссылка.
    pending_device: Option<Vec<u8>>,
    /// Окно закрыли с отменой раньше, чем пришла ссылка: отозвать, когда придёт.
    revoke_when_ready: bool,
}

impl cxx_qt::Initialize for qobject::Pairing {
    fn initialize(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| match event {
            FfiEvent::PairingReady { device_id, uri } => {
                let (device_id, uri) = (device_id.clone(), uri.clone());
                qt_thread.queue(move |pairing| pairing.ready(device_id, uri)).is_ok()
            }
            FfiEvent::DeviceLink { device_id, connected } => {
                let (device_id, connected) = (device_id.clone(), *connected);
                qt_thread.queue(move |pairing| pairing.linked(device_id, connected)).is_ok()
            }
            FfiEvent::PairingRevoked { .. } => qt_thread.queue(|pairing| pairing.refresh()).is_ok(),
            _ => true,
        });
    }
}

impl qobject::Pairing {
    pub fn refresh(mut self: Pin<&mut Self>) {
        let devices = account::core()
            .and_then(|core| core.client.devices().ok())
            .unwrap_or_default()
            .iter()
            .map(|device| {
                format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    account::to_hex(&device.device_id),
                    // Табуляция в названии сломала бы разбор.
                    device.label.replace(['\t', '\n'], " "),
                    device.paired_ms,
                    device.last_seen_ms,
                    u8::from(device.connected),
                    u8::from(device.cache_expired),
                    u8::from(device.reachable_anywhere),
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        self.as_mut().set_devices(QString::from(&devices));
        // Аккаунт закрыт — идущее сопряжение вместе с ним.
        if account::core().is_none() && self.pending {
            self.as_mut().close_window();
        }
    }

    pub fn start(mut self: Pin<&mut Self>, label: &QString) -> QString {
        // Сопрягает только полный клиент: у второго экрана своих сопряжений нет.
        let Some(core) = account::core() else { return QString::from("аккаунт не открыт") };
        if self.pending {
            return QString::default();
        }
        let label = label.to_string().trim().to_owned();
        if let Err(error) = core.client.pair_device(label.clone()) {
            return QString::from(&error.to_string());
        }
        self.as_mut().rust_mut().revoke_when_ready = false;
        self.as_mut().rust_mut().pending_device = None;
        self.as_mut().set_pending_label(QString::from(&label));
        self.as_mut().set_pending_uri(QString::default());
        self.as_mut().set_pending_connected(false);
        self.as_mut().set_pending(true);
        QString::default()
    }

    fn ready(mut self: Pin<&mut Self>, device_id: Vec<u8>, uri: String) {
        if self.pending && self.pending_uri.is_empty() {
            self.as_mut().rust_mut().pending_device = Some(device_id);
            self.as_mut().set_pending_uri(QString::from(&uri));
        } else if self.revoke_when_ready {
            self.as_mut().rust_mut().revoke_when_ready = false;
            if let Some(core) = account::core() {
                let _ = core.client.revoke_pairing(device_id);
            }
        }
        self.refresh();
    }

    fn linked(mut self: Pin<&mut Self>, device_id: Vec<u8>, connected: bool) {
        if connected && self.pending_device.as_ref() == Some(&device_id) {
            self.as_mut().set_pending_connected(true);
        }
        self.refresh();
    }

    /// Ссылка своё отработала: из памяти окна она уходит.
    fn close_window(mut self: Pin<&mut Self>) {
        self.as_mut().set_pending(false);
        self.as_mut().set_pending_uri(QString::default());
        self.as_mut().set_pending_connected(false);
        self.as_mut().rust_mut().pending_device = None;
    }

    pub fn finish(mut self: Pin<&mut Self>, revoke: bool) {
        if !self.pending {
            return;
        }
        if revoke && !self.pending_connected {
            match (self.pending_device.clone(), account::core()) {
                (Some(device_id), Some(core)) => {
                    let _ = core.client.revoke_pairing(device_id);
                }
                // Ссылка ещё не пришла: отзовём, когда придёт.
                _ => self.as_mut().rust_mut().revoke_when_ready = true,
            }
        }
        self.as_mut().close_window();
        self.refresh();
    }

    pub fn revoke(self: Pin<&mut Self>, device_id: &QString) -> QString {
        let (Some(core), Some(device_id)) = (account::core(), account::from_hex(&device_id.to_string())) else {
            return QString::from("аккаунт не открыт");
        };
        let done = core.client.revoke_pairing(device_id);
        self.refresh();
        match done {
            Ok(()) => QString::default(),
            Err(error) => QString::from(&error.to_string()),
        }
    }
}
