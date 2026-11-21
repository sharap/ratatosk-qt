//! Каналы (фаза 2): канал — это группа со вторым профилем, и состояние его
//! приезжает внутри группы. Здесь то, чего в группе не бывает: порода,
//! права, заявки, впущенные, выдачи, раздача — и команды к ним.
//!
//! Слова к состояниям канала говорит ядро: признак обязан утверждать то,
//! что протокол на самом деле знает, а своя строка разошлась бы
//! с поведением на первой же правке.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, known)]
        #[qproperty(QString, chat_id, cxx_name = "chatId")]
        #[qproperty(QString, title)]
        #[qproperty(QString, avatar)]
        // Порода: open — открытый, private — по приглашению, пусто —
        // представление канала ещё не приехало.
        #[qproperty(QString, kind)]
        // Владелец ли я.
        #[qproperty(bool, mine)]
        #[qproperty(bool, joined)]
        // Что вправе делать я прямо сейчас.
        #[qproperty(bool, can_write, cxx_name = "canWrite")]
        #[qproperty(bool, can_admit, cxx_name = "canAdmit")]
        #[qproperty(bool, can_evict, cxx_name = "canEvict")]
        #[qproperty(bool, can_edit, cxx_name = "canEdit")]
        // До какого момента действует моя выдача, мс; 0 — срока нет.
        #[qproperty(f64, rights_until_ms, cxx_name = "rightsUntilMs")]
        #[qproperty(i32, pow_bits, cxx_name = "powBits")]
        #[qproperty(bool, may_rotate, cxx_name = "mayRotate")]
        #[qproperty(bool, rotation_overdue, cxx_name = "rotationOverdue")]
        #[qproperty(bool, owner_unseen, cxx_name = "ownerUnseen")]
        #[qproperty(i32, grants_expiring, cxx_name = "grantsExpiring")]
        // Живых источников сейчас; -1 — канал мой, себе не раздают.
        #[qproperty(i32, sources_now, cxx_name = "sourcesNow")]
        #[qproperty(i32, seeds_known, cxx_name = "seedsKnown")]
        #[qproperty(i32, awaiting_blocks, cxx_name = "awaitingBlocks")]
        // Чем объяснить тишину — слова ядра; пусто — всё в порядке.
        #[qproperty(QString, signal_text, cxx_name = "signalText")]
        // off, quiet, announced.
        #[qproperty(QString, seeding)]
        // everyone, contacts, verified.
        #[qproperty(QString, sharing)]
        // Списки строками с табуляцией между полями.
        // Заявки: ключ, имя, когда пришла (мс).
        #[qproperty(QString, requests)]
        // Впущенные: ключ, имя, кто впустил.
        #[qproperty(QString, admits)]
        // Выдачи: ключ, имя, писать, впускать, исключать, править (1/0),
        // до какого момента (мс), 1 — действует.
        #[qproperty(QString, grants)]
        // Раздающие: ключ, годна до (мс), 1 — подпись сошлась.
        #[qproperty(QString, seeds)]
        // Тянем ли более раннюю историю и уткнулись ли в дно.
        #[qproperty(bool, pulling)]
        #[qproperty(bool, history_ended, cxx_name = "historyEnded")]
        type ChannelCard = super::ChannelCardRust;

        #[qinvokable]
        fn load(self: Pin<&mut ChannelCard>, chat_id: &QString);

        // Действия отвечают строкой: пусто — принято, иначе текст отказа.

        /// Ссылка на канал — запросом и в момент показа: иначе устаревала
        /// бы молча. Отказ — строкой с «!» в начале.
        #[qinvokable]
        fn link(self: &ChannelCard) -> QString;

        #[qinvokable]
        fn rename(self: Pin<&mut ChannelCard>, title: &QString) -> QString;

        /// Отписка: уносит и архив.
        #[qinvokable]
        fn unsubscribe(self: Pin<&mut ChannelCard>) -> QString;

        /// Впускает человека; впускаемый обязан быть контактом.
        #[qinvokable]
        fn admit(self: Pin<&mut ChannelCard>, peer_ik: &QString) -> QString;

        /// Выдаёт или снимает право; снятие — выдача с пустым набором.
        #[qinvokable]
        #[cxx_name = "grant"]
        fn grant(
            self: Pin<&mut ChannelCard>,
            peer_ik: &QString,
            write: bool,
            admit: bool,
            evict: bool,
            edit: bool,
            until_ms: f64,
        ) -> QString;

        #[qinvokable]
        #[cxx_name = "rotateKey"]
        fn rotate_key(self: Pin<&mut ChannelCard>) -> QString;

        #[qinvokable]
        #[cxx_name = "applyPow"]
        fn apply_pow(self: Pin<&mut ChannelCard>, bits: i32) -> QString;

        #[qinvokable]
        #[cxx_name = "applySeeding"]
        fn apply_seeding(self: Pin<&mut ChannelCard>, mode: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "applySharing"]
        fn apply_sharing(self: Pin<&mut ChannelCard>, level: &QString) -> QString;

        /// Просит более раннюю историю канала. Ответа у команды нет: блоки
        /// приедут обычной дорогой, а «глубже ничего нет» скажет событие.
        #[qinvokable]
        #[cxx_name = "pullOlder"]
        fn pull_older(self: Pin<&mut ChannelCard>) -> QString;

        #[qinvokable]
        #[cxx_name = "clearChat"]
        fn clear_chat(self: Pin<&mut ChannelCard>) -> QString;

        #[qinvokable]
        #[cxx_name = "setAvatarFile"]
        fn set_avatar_file(self: Pin<&mut ChannelCard>, path: &QString) -> QString;
    }

    impl cxx_qt::Threading for ChannelCard {}
    impl cxx_qt::Initialize for ChannelCard {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // Обязательные тексты: каждый показывается до действия.
        #[qproperty(QString, open_notice, cxx_name = "openNotice")]
        #[qproperty(QString, private_notice, cxx_name = "privateNotice")]
        #[qproperty(QString, admitter_grant_notice, cxx_name = "admitterGrantNotice")]
        #[qproperty(QString, key_rotation_notice, cxx_name = "keyRotationNotice")]
        #[qproperty(QString, sharing_notice, cxx_name = "sharingNotice")]
        #[qproperty(QString, seeding_notice, cxx_name = "seedingNotice")]
        #[qproperty(QString, sharing_level_notice, cxx_name = "sharingLevelNotice")]
        #[qproperty(QString, not_in_channel_text, cxx_name = "notInChannelText")]
        #[qproperty(QString, preview_notice, cxx_name = "previewNotice")]
        #[qproperty(QString, slow_path_notice, cxx_name = "slowPathNotice")]
        #[qproperty(QString, history_none_notice, cxx_name = "historyNoneNotice")]
        type Channels = super::ChannelsRust;

        /// Ответ на предпросмотр: что рассказал документ, подписанный
        /// владельцем. Приходит, только пока его ждут.
        #[qsignal]
        fn previewed(self: Pin<&mut Channels>, title: QString, open: bool, pow_bits: i32);

        /// Порода задаётся один раз: «открытый» и «по приглашению» —
        /// разные обещания.
        #[qinvokable]
        fn create(self: &Channels, title: &QString, open: bool) -> QString;

        /// Подписка по ссылке `ratatosk:v0:channel:…`.
        #[qinvokable]
        fn subscribe(self: &Channels, uri: &QString) -> QString;

        /// Предпросмотр по ссылке: владелец узнает, что каналом
        /// интересуются. Ответа может и не быть — это не отказ.
        #[qinvokable]
        fn preview(self: Pin<&mut Channels>, uri: &QString) -> QString;

        /// Окно предпросмотра закрыли: опоздавший ответ больше не нужен.
        #[qinvokable]
        #[cxx_name = "forgetPreview"]
        fn forget_preview(self: Pin<&mut Channels>);

        /// Просить ли сказать, когда этот канал откроется.
        #[qinvokable]
        #[cxx_name = "announceWhenOpen"]
        fn announce_when_open(self: &Channels, chat_id: &QString, announce: bool);

        #[qinvokable]
        #[cxx_name = "willAnnounce"]
        fn will_announce(self: &Channels, chat_id: &QString) -> bool;
    }

    impl cxx_qt::Threading for Channels {}
    impl cxx_qt::Initialize for Channels {}
}

use std::pin::Pin;
use std::sync::Arc;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use ratatosk_ffi::{FfiChannel, FfiChannelRights, FfiChannelSignal, FfiEvent, FfiSeeding, FfiSharingLevel};

use crate::{account, avatars, prefs};

fn verdict<E: std::fmt::Display>(result: Result<(), E>) -> QString {
    match result {
        Ok(()) => QString::default(),
        Err(error) => QString::from(&error.to_string()),
    }
}

fn closed() -> QString {
    QString::from("аккаунт не открыт")
}

/// Табуляция и перевод строки в чужом имени сломали бы разбор списка.
fn field(text: &str) -> String {
    text.replace(['\t', '\n'], " ")
}

/// Ключ настройки «сказать, когда канал откроется». Просьба живёт на диске:
/// ожидание меряется часами и перезапуск переживать обязано.
pub fn announce_key(chat_hex: &str) -> String {
    format!("announce_open.{chat_hex}")
}

/// Слова к признаку канала; «всё в порядке» слов не требует.
pub fn signal_text(channel: &FfiChannel) -> String {
    match channel.signal {
        FfiChannelSignal::Fine => String::new(),
        ref signal => ratatosk_ffi::channel_signal_text(signal.clone()),
    }
}

/// Почему в канале закрыто поле ввода: ok, awaiting (ждём впуска),
/// unreadable (читать пока нечем), noRight (права писать нет).
///
/// Спрашивается право, а не состав: состоять в канале и мочь говорить —
/// разные вещи. Право уже посчитано ядром с учётом срока.
pub fn input_state(channel: &FfiChannel) -> &'static str {
    if channel.awaiting {
        "awaiting"
    } else if !channel.readable {
        "unreadable"
    } else if channel.rights.write {
        "ok"
    } else {
        "noRight"
    }
}

// --- Карточка канала ---------------------------------------------------------

#[derive(Default)]
pub struct ChannelCardRust {
    known: bool,
    chat_id: QString,
    title: QString,
    avatar: QString,
    kind: QString,
    mine: bool,
    joined: bool,
    can_write: bool,
    can_admit: bool,
    can_evict: bool,
    can_edit: bool,
    rights_until_ms: f64,
    pow_bits: i32,
    may_rotate: bool,
    rotation_overdue: bool,
    owner_unseen: bool,
    grants_expiring: i32,
    sources_now: i32,
    seeds_known: i32,
    awaiting_blocks: i32,
    signal_text: QString,
    seeding: QString,
    sharing: QString,
    requests: QString,
    admits: QString,
    grants: QString,
    seeds: QString,
    pulling: bool,
    history_ended: bool,
}

impl cxx_qt::Initialize for qobject::ChannelCard {
    fn initialize(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| match event {
            FfiEvent::FileProgress { .. } | FfiEvent::FileSending { .. } => true,
            // «Глубже ничего нет» — единственное, что снимает полоску запроса.
            FfiEvent::ChannelHistoryEnd { chat_id } => {
                let chat = account::to_hex(chat_id);
                qt_thread.queue(move |card| card.history_end(chat)).is_ok()
            }
            _ => qt_thread.queue(|card| card.reload()).is_ok(),
        });
    }
}

impl qobject::ChannelCard {
    pub fn load(mut self: Pin<&mut Self>, chat_id: &QString) {
        if *chat_id != self.chat_id {
            self.as_mut().set_pulling(false);
            self.as_mut().set_history_ended(false);
        }
        self.as_mut().set_chat_id(chat_id.clone());
        self.reload();
    }

    fn history_end(mut self: Pin<&mut Self>, chat: String) {
        if self.chat_id.to_string() == chat {
            self.as_mut().set_pulling(false);
            self.as_mut().set_history_ended(true);
        }
    }

    fn reload(mut self: Pin<&mut Self>) {
        let chat = account::from_hex(&self.chat_id.to_string()).filter(|chat| !chat.is_empty());
        let found = account::core().zip(chat).and_then(|(core, chat)| {
            let group = core.client.groups().ok()?.into_iter().find(|group| group.chat_id == chat)?;
            let channel = group.channel.clone()?;
            Some((core, group, channel))
        });
        let Some((core, group, channel)) = found else {
            return self.set_known(false);
        };
        let client = &core.client;
        let chat = group.chat_id.clone();
        let avatar = if group.avatar_ms > 0 { avatars::of_group(client, &chat) } else { String::new() };
        self.as_mut().set_title(QString::from(&group.title));
        self.as_mut().set_avatar(QString::from(&avatar));
        self.as_mut().set_kind(QString::from(match channel.open {
            Some(true) => "open",
            Some(false) => "private",
            None => "",
        }));
        self.as_mut().set_mine(group.mine);
        self.as_mut().set_joined(group.joined);
        self.as_mut().set_can_write(channel.rights.write);
        self.as_mut().set_can_admit(channel.rights.admit);
        self.as_mut().set_can_evict(channel.rights.evict);
        self.as_mut().set_can_edit(channel.rights.edit);
        self.as_mut().set_rights_until_ms(channel.rights_until_ms as f64);
        self.as_mut().set_pow_bits(channel.pow_bits as i32);
        self.as_mut().set_may_rotate(channel.may_rotate);
        self.as_mut().set_rotation_overdue(channel.rotation_overdue);
        self.as_mut().set_owner_unseen(channel.owner_unseen);
        self.as_mut().set_grants_expiring(channel.grants_expiring as i32);
        self.as_mut().set_sources_now(channel.sources_now.map_or(-1, |sources| sources as i32));
        self.as_mut().set_seeds_known(channel.seeds_known as i32);
        self.as_mut().set_awaiting_blocks(channel.awaiting_blocks as i32);
        self.as_mut().set_signal_text(QString::from(&signal_text(&channel)));

        let seeding = match client.seeding_mode(chat.clone()).unwrap_or(FfiSeeding::Quiet) {
            FfiSeeding::Off => "off",
            FfiSeeding::Quiet => "quiet",
            FfiSeeding::Announced => "announced",
        };
        let sharing = match client.sharing_level(chat.clone()).unwrap_or(FfiSharingLevel::Everyone) {
            FfiSharingLevel::Everyone => "everyone",
            FfiSharingLevel::Contacts => "contacts",
            FfiSharingLevel::Verified => "verified",
        };
        self.as_mut().set_seeding(QString::from(seeding));
        self.as_mut().set_sharing(QString::from(sharing));

        // Заявки, впущенных и выдачи ядро держит у владельца: у читателя
        // они пусты, и это не пропуск.
        let requests = client
            .channel_requests(chat.clone())
            .unwrap_or_default()
            .iter()
            .map(|r| format!("{}\t{}\t{}", account::to_hex(&r.who), field(&r.name), r.received_ms))
            .collect::<Vec<_>>()
            .join("\n");
        let admits = client
            .channel_admits(chat.clone())
            .unwrap_or_default()
            .iter()
            .map(|a| format!("{}\t{}\t{}", account::to_hex(&a.who), field(&a.name), field(&a.admitted_by_name)))
            .collect::<Vec<_>>()
            .join("\n");
        let grants = client
            .channel_grants(chat.clone())
            .unwrap_or_default()
            .iter()
            .map(|g| {
                format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    account::to_hex(&g.who),
                    field(&g.name),
                    u8::from(g.rights.write),
                    u8::from(g.rights.admit),
                    u8::from(g.rights.evict),
                    u8::from(g.rights.edit),
                    g.until_ms,
                    u8::from(g.live),
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let seeds = client
            .channel_seeds(chat)
            .unwrap_or_default()
            .iter()
            .map(|s| format!("{}\t{}\t{}", account::to_hex(&s.who), s.valid_until_ms, u8::from(s.verified)))
            .collect::<Vec<_>>()
            .join("\n");
        self.as_mut().set_requests(QString::from(&requests));
        self.as_mut().set_admits(QString::from(&admits));
        self.as_mut().set_grants(QString::from(&grants));
        self.as_mut().set_seeds(QString::from(&seeds));
        self.set_known(true);
    }

    fn target(&self) -> Option<(Arc<account::Core>, Vec<u8>)> {
        let core = account::core()?;
        let chat = account::from_hex(&self.chat_id.to_string()).filter(|chat| !chat.is_empty())?;
        self.known.then_some((core, chat))
    }

    fn ik(peer_ik: &QString) -> Option<Vec<u8>> {
        account::from_hex(&peer_ik.to_string()).filter(|ik| !ik.is_empty())
    }

    pub fn link(&self) -> QString {
        let Some((core, chat)) = self.target() else { return QString::from("!аккаунт не открыт") };
        QString::from(&match core.client.channel_link(chat) {
            Ok(link) => link,
            Err(error) => format!("!{error}"),
        })
    }

    pub fn rename(self: Pin<&mut Self>, title: &QString) -> QString {
        let Some((core, chat)) = self.target() else { return closed() };
        verdict(core.client.rename_group(chat, title.to_string().trim().to_owned()))
    }

    pub fn unsubscribe(self: Pin<&mut Self>) -> QString {
        let Some((core, chat)) = self.target() else { return closed() };
        prefs::set(&announce_key(&account::to_hex(&chat)), None);
        verdict(core.client.unsubscribe_from_channel(chat))
    }

    pub fn admit(self: Pin<&mut Self>, peer_ik: &QString) -> QString {
        let (Some((core, chat)), Some(peer_ik)) = (self.target(), Self::ik(peer_ik)) else { return closed() };
        let done = verdict(core.client.admit_to_channel(chat, peer_ik));
        self.reload();
        done
    }

    #[allow(clippy::too_many_arguments)]
    pub fn grant(
        self: Pin<&mut Self>,
        peer_ik: &QString,
        write: bool,
        admit: bool,
        evict: bool,
        edit: bool,
        until_ms: f64,
    ) -> QString {
        let (Some((core, chat)), Some(peer_ik)) = (self.target(), Self::ik(peer_ik)) else { return closed() };
        let rights = FfiChannelRights { write, admit, evict, edit };
        let done = verdict(core.client.set_channel_right(chat, peer_ik, rights, until_ms.max(0.0) as u64));
        self.reload();
        done
    }

    pub fn rotate_key(self: Pin<&mut Self>) -> QString {
        let Some((core, chat)) = self.target() else { return closed() };
        verdict(core.client.rotate_channel_key(chat))
    }

    pub fn apply_pow(self: Pin<&mut Self>, bits: i32) -> QString {
        let Some((core, chat)) = self.target() else { return closed() };
        let Ok(bits) = u32::try_from(bits) else { return QString::from("Число бит — неотрицательное") };
        verdict(core.client.set_channel_pow(chat, bits))
    }

    pub fn apply_seeding(self: Pin<&mut Self>, mode: &QString) -> QString {
        let Some((core, chat)) = self.target() else { return closed() };
        let mode = match mode.to_string().as_str() {
            "off" => FfiSeeding::Off,
            "announced" => FfiSeeding::Announced,
            _ => FfiSeeding::Quiet,
        };
        let done = verdict(core.client.set_seeding(chat, mode));
        self.reload();
        done
    }

    pub fn apply_sharing(self: Pin<&mut Self>, level: &QString) -> QString {
        let Some((core, chat)) = self.target() else { return closed() };
        let level = match level.to_string().as_str() {
            "contacts" => FfiSharingLevel::Contacts,
            "verified" => FfiSharingLevel::Verified,
            _ => FfiSharingLevel::Everyone,
        };
        let done = verdict(core.client.set_sharing_level(Some(chat), Some(level)));
        self.reload();
        done
    }

    pub fn pull_older(mut self: Pin<&mut Self>) -> QString {
        let Some((core, chat)) = self.target() else { return closed() };
        let done = core.client.pull_older_history(chat);
        if done.is_ok() {
            self.as_mut().set_pulling(true);
            self.as_mut().set_history_ended(false);
        }
        verdict(done)
    }

    pub fn clear_chat(self: Pin<&mut Self>) -> QString {
        let Some((core, chat)) = self.target() else { return closed() };
        verdict(core.client.clear_chat(chat))
    }

    pub fn set_avatar_file(self: Pin<&mut Self>, path: &QString) -> QString {
        let Some((core, chat)) = self.target() else { return closed() };
        let path = path.to_string();
        let bytes = if path.is_empty() {
            None
        } else {
            match avatars::take_picked(&path) {
                Ok(bytes) => Some(bytes),
                Err(refusal) => return QString::from(&refusal),
            }
        };
        let done = verdict(core.client.set_group_avatar(chat.clone(), bytes));
        avatars::forget_group(&chat);
        self.reload();
        done
    }
}

// --- Заведение и подписка ----------------------------------------------------

pub struct ChannelsRust {
    open_notice: QString,
    private_notice: QString,
    admitter_grant_notice: QString,
    key_rotation_notice: QString,
    sharing_notice: QString,
    seeding_notice: QString,
    sharing_level_notice: QString,
    not_in_channel_text: QString,
    preview_notice: QString,
    slow_path_notice: QString,
    history_none_notice: QString,
    /// Ждём ли ответа на предпросмотр прямо сейчас. Без этого признака
    /// опоздавший ответ всплыл бы в следующем окне — с чужой ссылкой
    /// и чужим названием.
    awaiting_preview: bool,
}

impl Default for ChannelsRust {
    fn default() -> Self {
        Self {
            open_notice: QString::from(&ratatosk_ffi::open_channel_notice()),
            private_notice: QString::from(&ratatosk_ffi::private_channel_notice()),
            admitter_grant_notice: QString::from(&ratatosk_ffi::admitter_grant_notice()),
            key_rotation_notice: QString::from(&ratatosk_ffi::key_rotation_notice()),
            sharing_notice: QString::from(&ratatosk_ffi::sharing_notice()),
            seeding_notice: QString::from(&ratatosk_ffi::seeding_notice()),
            sharing_level_notice: QString::from(&ratatosk_ffi::sharing_level_notice()),
            not_in_channel_text: QString::from(&ratatosk_ffi::message_not_in_the_channel_text()),
            preview_notice: QString::from(&ratatosk_ffi::channel_preview_notice()),
            slow_path_notice: QString::from(&ratatosk_ffi::channel_slow_path_notice()),
            history_none_notice: QString::from(&ratatosk_ffi::channel_history_none_notice()),
            awaiting_preview: false,
        }
    }
}

impl cxx_qt::Initialize for qobject::Channels {
    fn initialize(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| match event {
            FfiEvent::ChannelPreviewed { title, open, pow_bits, .. } => {
                let (title, open, pow_bits) = (title.clone(), *open, *pow_bits as i32);
                qt_thread
                    .queue(move |mut channels| {
                        // Ответ нужен, только пока его ждут.
                        if channels.awaiting_preview {
                            channels.as_mut().rust_mut().awaiting_preview = false;
                            channels.previewed(QString::from(&title), open, pow_bits);
                        }
                    })
                    .is_ok()
            }
            _ => true,
        });
    }
}

impl qobject::Channels {
    pub fn create(&self, title: &QString, open: bool) -> QString {
        let Some(core) = account::core() else { return closed() };
        // Глубина истории своего экрана ещё не имеет: просим «всё». «Ничего»
        // молча отрезало бы от пришедших завтра сказанное сегодня.
        verdict(core.client.create_channel(title.to_string().trim().to_owned(), open, true))
    }

    pub fn subscribe(&self, uri: &QString) -> QString {
        let Some(core) = account::core() else { return closed() };
        verdict(core.client.subscribe_to_channel(uri.to_string().trim().to_owned()))
    }

    pub fn preview(mut self: Pin<&mut Self>, uri: &QString) -> QString {
        let Some(core) = account::core() else { return closed() };
        let done = core.client.preview_channel(uri.to_string().trim().to_owned());
        self.as_mut().rust_mut().awaiting_preview = done.is_ok();
        verdict(done)
    }

    pub fn forget_preview(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().awaiting_preview = false;
    }

    pub fn announce_when_open(&self, chat_id: &QString, announce: bool) {
        prefs::set(&announce_key(&chat_id.to_string()), announce.then_some("1"));
    }

    pub fn will_announce(&self, chat_id: &QString) -> bool {
        prefs::get(&announce_key(&chat_id.to_string())).is_some()
    }
}
