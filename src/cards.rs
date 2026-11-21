//! Карточка контакта и карточка группы: то, что показывают их экраны,
//! и действия над ними.
//!
//! Команды ядру уходят в очередь: «принято» здесь значит «ядро взяло
//! команду», а отказ по существу приходит событием `CommandRefused` —
//! его показывает окно (см. `Session::refused`).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // Есть ли такой человек в контактах. `false` — участник группы,
        // с которым личного чата нет.
        #[qproperty(bool, known)]
        #[qproperty(QString, chat_id, cxx_name = "chatId")]
        #[qproperty(QString, peer_ik, cxx_name = "peerIk")]
        // Имя для показа: своё для него, а без него — из его карточки.
        #[qproperty(QString, name)]
        #[qproperty(QString, card_name, cxx_name = "cardName")]
        #[qproperty(QString, local_name, cxx_name = "localName")]
        #[qproperty(QString, fingerprint)]
        #[qproperty(bool, verified)]
        #[qproperty(bool, online)]
        #[qproperty(QString, avatar)]
        type ContactCard = super::ContactCardRust;

        /// Показывает контакт этого чата и следит за его изменениями.
        #[qinvokable]
        fn load(self: Pin<&mut ContactCard>, chat_id: &QString);

        // Действия отвечают строкой: пусто — принято, иначе текст отказа.

        /// Своё имя для контакта; пустое возвращает имя из карточки.
        #[qinvokable]
        fn rename(self: Pin<&mut ContactCard>, local_name: &QString) -> QString;

        /// Сверка отпечатка: подтвердить или отозвать.
        #[qinvokable]
        fn verify(self: Pin<&mut ContactCard>, verified: bool) -> QString;

        /// Удаляет контакт; `purge` — вместе с перепиской.
        #[qinvokable]
        fn remove(self: Pin<&mut ContactCard>, purge: bool) -> QString;

        /// Стирает переписку у себя.
        #[qinvokable]
        #[cxx_name = "clearChat"]
        fn clear_chat(self: Pin<&mut ContactCard>) -> QString;

        /// Отправляет карточку этого человека в другой чат.
        #[qinvokable]
        fn share(self: Pin<&mut ContactCard>, to_chat: &QString) -> QString;
    }

    impl cxx_qt::Threading for ContactCard {}
    impl cxx_qt::Initialize for ContactCard {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, known)]
        #[qproperty(QString, chat_id, cxx_name = "chatId")]
        #[qproperty(QString, title)]
        // Создатель ли я. Исключать вправе создатель, который в группе.
        #[qproperty(bool, mine)]
        // Состою ли я в группе сейчас; `false` — переписка только для чтения.
        #[qproperty(bool, joined)]
        #[qproperty(f64, created_ms, cxx_name = "createdMs")]
        #[qproperty(QString, avatar)]
        // Состав строками: «ключ, табуляция, имя, табуляция, 1 — это я».
        #[qproperty(QString, members)]
        type GroupCard = super::GroupCardRust;

        #[qinvokable]
        fn load(self: Pin<&mut GroupCard>, chat_id: &QString);

        #[qinvokable]
        fn rename(self: Pin<&mut GroupCard>, title: &QString) -> QString;

        #[qinvokable]
        fn invite(self: Pin<&mut GroupCard>, peer_ik: &QString) -> QString;

        #[qinvokable]
        fn evict(self: Pin<&mut GroupCard>, peer_ik: &QString) -> QString;

        #[qinvokable]
        fn leave(self: Pin<&mut GroupCard>) -> QString;

        #[qinvokable]
        #[cxx_name = "clearChat"]
        fn clear_chat(self: Pin<&mut GroupCard>) -> QString;

        /// Ставит картинку из файла, подготовленного окном; пустой путь
        /// убирает картинку.
        #[qinvokable]
        #[cxx_name = "setAvatarFile"]
        fn set_avatar_file(self: Pin<&mut GroupCard>, path: &QString) -> QString;
    }

    impl cxx_qt::Threading for GroupCard {}
    impl cxx_qt::Initialize for GroupCard {}
}

use std::pin::Pin;
use std::sync::Arc;

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use ratatosk_ffi::FfiEvent;

use crate::{account, avatars, data};

fn verdict<E: std::fmt::Display>(result: Result<(), E>) -> QString {
    match result {
        Ok(()) => QString::default(),
        Err(error) => QString::from(&error.to_string()),
    }
}

fn closed() -> QString {
    QString::from("аккаунт не открыт")
}

/// Ход передачи файла карточек не меняет, а сыплется часто.
fn worth_a_reload(event: &FfiEvent) -> bool {
    !matches!(event, FfiEvent::FileProgress { .. } | FfiEvent::FileSending { .. })
}

// --- Контакт -----------------------------------------------------------------

#[derive(Default)]
pub struct ContactCardRust {
    known: bool,
    chat_id: QString,
    peer_ik: QString,
    name: QString,
    card_name: QString,
    local_name: QString,
    fingerprint: QString,
    verified: bool,
    online: bool,
    avatar: QString,
}

impl cxx_qt::Initialize for qobject::ContactCard {
    fn initialize(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| {
            !worth_a_reload(event) || qt_thread.queue(|card| card.reload()).is_ok()
        });
    }
}

impl qobject::ContactCard {
    pub fn load(mut self: Pin<&mut Self>, chat_id: &QString) {
        self.as_mut().set_chat_id(chat_id.clone());
        self.reload();
    }

    fn reload(mut self: Pin<&mut Self>) {
        let chat = account::from_hex(&self.chat_id.to_string()).filter(|chat| !chat.is_empty());
        let found = chat.and_then(|chat| {
            let contact = data::contacts().into_iter().find(|contact| contact.chat_id == chat)?;
            let avatar = if contact.has_avatar { avatars::of_contact(&contact.peer_ik) } else { String::new() };
            Some((contact, avatar))
        });
        let Some((contact, avatar)) = found else {
            return self.set_known(false);
        };
        let shown = contact.local_name.clone().unwrap_or_else(|| contact.display_name.clone());
        self.as_mut().set_peer_ik(QString::from(&account::to_hex(&contact.peer_ik)));
        self.as_mut().set_name(QString::from(&shown));
        self.as_mut().set_card_name(QString::from(&contact.display_name));
        self.as_mut().set_local_name(QString::from(&contact.local_name.unwrap_or_default()));
        self.as_mut().set_fingerprint(QString::from(&contact.fingerprint));
        self.as_mut().set_verified(contact.verified);
        self.as_mut().set_online(contact.seen_on_lan);
        self.as_mut().set_avatar(QString::from(&avatar));
        self.set_known(true);
    }

    /// Ключ и чат показанного контакта.
    fn shown(&self) -> Option<(Vec<u8>, Vec<u8>)> {
        let peer_ik = account::from_hex(&self.peer_ik.to_string()).filter(|ik| !ik.is_empty())?;
        let chat = account::from_hex(&self.chat_id.to_string()).filter(|chat| !chat.is_empty())?;
        self.known.then_some((peer_ik, chat))
    }

    /// То же вместе с ядром полного клиента: своё имя для контакта, сверка
    /// и удаление есть только у него — у второго экрана ключей нет.
    fn target(&self) -> Option<(Arc<account::Core>, Vec<u8>, Vec<u8>)> {
        let core = account::core()?;
        let (peer_ik, chat) = self.shown()?;
        Some((core, peer_ik, chat))
    }

    pub fn rename(self: Pin<&mut Self>, local_name: &QString) -> QString {
        let Some((core, peer_ik, _)) = self.target() else { return closed() };
        let name = Some(local_name.to_string().trim().to_owned()).filter(|name| !name.is_empty());
        let done = verdict(core.client.set_local_name(peer_ik, name));
        self.reload();
        done
    }

    pub fn verify(self: Pin<&mut Self>, verified: bool) -> QString {
        let Some((core, peer_ik, _)) = self.target() else { return closed() };
        let done = if verified {
            verdict(core.client.mark_verified(peer_ik))
        } else {
            verdict(core.client.revoke_verification(peer_ik))
        };
        self.reload();
        done
    }

    pub fn remove(self: Pin<&mut Self>, purge: bool) -> QString {
        let Some((core, peer_ik, _)) = self.target() else { return closed() };
        verdict(core.client.delete_contact(peer_ik, purge))
    }

    pub fn clear_chat(self: Pin<&mut Self>) -> QString {
        let Some((_, chat)) = self.shown() else { return closed() };
        verdict(data::clear_chat(chat))
    }

    pub fn share(self: Pin<&mut Self>, to_chat: &QString) -> QString {
        let Some((peer_ik, _)) = self.shown() else { return closed() };
        let Some(to_chat) = account::from_hex(&to_chat.to_string()).filter(|chat| !chat.is_empty()) else {
            return QString::from("чат не выбран");
        };
        verdict(data::share_contact(to_chat, peer_ik))
    }
}

// --- Группа ------------------------------------------------------------------

#[derive(Default)]
pub struct GroupCardRust {
    known: bool,
    chat_id: QString,
    title: QString,
    mine: bool,
    joined: bool,
    created_ms: f64,
    avatar: QString,
    members: QString,
}

impl cxx_qt::Initialize for qobject::GroupCard {
    fn initialize(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| {
            !worth_a_reload(event) || qt_thread.queue(|card| card.reload()).is_ok()
        });
    }
}

impl qobject::GroupCard {
    pub fn load(mut self: Pin<&mut Self>, chat_id: &QString) {
        self.as_mut().set_chat_id(chat_id.clone());
        self.reload();
    }

    fn reload(mut self: Pin<&mut Self>) {
        let chat = account::from_hex(&self.chat_id.to_string()).filter(|chat| !chat.is_empty());
        let found = chat.and_then(|chat| {
            // У второго экрана состав приезжает отдельным запросом.
            data::want_members(&chat);
            let group = data::groups().into_iter().find(|group| group.chat_id == chat)?;
            let avatar = if group.avatar_ms > 0 { avatars::of_group(&group.chat_id) } else { String::new() };
            Some((group, avatar))
        });
        let Some((group, avatar)) = found else {
            return self.set_known(false);
        };
        let members = group
            .members
            .iter()
            // Табуляция и перевод строки в имени сломали бы разбор в окне.
            .map(|member| {
                let name = member.name.replace(['\t', '\n'], " ");
                format!("{}\t{name}\t{}", account::to_hex(&member.ik), u8::from(member.mine))
            })
            .collect::<Vec<_>>()
            .join("\n");
        self.as_mut().set_title(QString::from(&group.title));
        self.as_mut().set_mine(group.mine);
        self.as_mut().set_joined(group.joined);
        self.as_mut().set_created_ms(group.created_ms as f64);
        self.as_mut().set_avatar(QString::from(&avatar));
        self.as_mut().set_members(QString::from(&members));
        self.set_known(true);
    }

    fn target(&self) -> Option<Vec<u8>> {
        let chat = account::from_hex(&self.chat_id.to_string()).filter(|chat| !chat.is_empty())?;
        (self.known && data::open().is_some()).then_some(chat)
    }

    fn ik(peer_ik: &QString) -> Option<Vec<u8>> {
        account::from_hex(&peer_ik.to_string()).filter(|ik| !ik.is_empty())
    }

    pub fn rename(self: Pin<&mut Self>, title: &QString) -> QString {
        let Some(chat) = self.target() else { return closed() };
        verdict(data::rename_group(chat, title.to_string().trim().to_owned()))
    }

    pub fn invite(self: Pin<&mut Self>, peer_ik: &QString) -> QString {
        let (Some(chat), Some(peer_ik)) = (self.target(), Self::ik(peer_ik)) else { return closed() };
        verdict(data::invite_to_group(chat, peer_ik))
    }

    pub fn evict(self: Pin<&mut Self>, peer_ik: &QString) -> QString {
        let (Some(chat), Some(peer_ik)) = (self.target(), Self::ik(peer_ik)) else { return closed() };
        verdict(data::evict_from_group(chat, peer_ik))
    }

    pub fn leave(self: Pin<&mut Self>) -> QString {
        let Some(chat) = self.target() else { return closed() };
        verdict(data::leave_group(chat))
    }

    pub fn clear_chat(self: Pin<&mut Self>) -> QString {
        let Some(chat) = self.target() else { return closed() };
        verdict(data::clear_chat(chat))
    }

    pub fn set_avatar_file(self: Pin<&mut Self>, path: &QString) -> QString {
        let Some(chat) = self.target() else { return closed() };
        let path = path.to_string();
        let bytes = if path.is_empty() {
            None
        } else {
            match avatars::take_picked(&path) {
                Ok(bytes) => Some(bytes),
                Err(refusal) => return QString::from(&refusal),
            }
        };
        let done = verdict(data::set_group_avatar(chat.clone(), bytes));
        avatars::forget_group(&chat);
        self.reload();
        done
    }
}
