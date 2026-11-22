//! Две модели списков: чаты и сообщения открытого чата.
//!
//! Обе — `QAbstractListModel`, написанные на Rust. События ядра приходят
//! с его потока и переводятся на поток Qt через `qt_thread().queue`.
//!
//! Запросы к ядру здесь идут с потока окна. Для пробы это честно: видно,
//! сколько они стоят. В приложении чтение уйдёт на свой поток.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++Qt" {
        include!(<QtCore/QAbstractListModel>);
        #[qobject]
        type QAbstractListModel;
    }

    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvector.h");
        type QVector_i32 = cxx_qt_lib::QVector<i32>;
    }

    // --- Аккаунты на экране входа ------------------------------------------

    extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        type AccountListModel = super::AccountListModelRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut AccountListModel>);

        #[qinvokable]
        #[cxx_override]
        fn data(self: &AccountListModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &AccountListModel) -> QHash_i32_QByteArray;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &AccountListModel, parent: &QModelIndex) -> i32;
    }

    unsafe extern "RustQt" {
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut AccountListModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut AccountListModel>);
    }

    impl cxx_qt::Initialize for AccountListModel {}

    // --- Контакты ------------------------------------------------------------

    extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        type ContactListModel = super::ContactListModelRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut ContactListModel>);

        #[qinvokable]
        #[cxx_override]
        fn data(self: &ContactListModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &ContactListModel) -> QHash_i32_QByteArray;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &ContactListModel, parent: &QModelIndex) -> i32;
    }

    unsafe extern "RustQt" {
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut ContactListModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut ContactListModel>);
    }

    impl cxx_qt::Threading for ContactListModel {}
    impl cxx_qt::Initialize for ContactListModel {}

    // --- Список чатов -------------------------------------------------------

    extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        type ChatListModel = super::ChatListModelRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut ChatListModel>);

        /// Пора сказать уведомлением: ключ (одно уведомление на ключ),
        /// чат, заголовок и текст. Что показывать, решено здесь — с учётом
        /// настроек «имя отправителя» и «текст сообщения».
        #[qsignal]
        fn announce(self: Pin<&mut ChatListModel>, key: QString, chat_id: QString, title: QString, body: QString);

        /// Какой чат сейчас виден человеку: его непрочитанное обнуляется
        /// и больше не копится. Пустая строка — никакой.
        #[qinvokable]
        #[cxx_name = "setActive"]
        fn set_active(self: Pin<&mut ChatListModel>, chat_id: &QString);

        #[qinvokable]
        #[cxx_override]
        fn data(self: &ChatListModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &ChatListModel) -> QHash_i32_QByteArray;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &ChatListModel, parent: &QModelIndex) -> i32;
    }

    unsafe extern "RustQt" {
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut ChatListModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut ChatListModel>);
    }

    impl cxx_qt::Threading for ChatListModel {}
    impl cxx_qt::Initialize for ChatListModel {}

    // --- Сообщения чата -----------------------------------------------------

    extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        #[qproperty(QString, chat_id, cxx_name = "chatId", READ, NOTIFY)]
        // Раньше листать некуда: начало переписки.
        #[qproperty(bool, at_start, cxx_name = "atStart", READ, NOTIFY)]
        type MessageListModel = super::MessageListModelRust;

        /// Открывает чат; пустая строка закрывает.
        #[qinvokable]
        fn open(self: Pin<&mut MessageListModel>, chat_id: &QString);

        /// Отправляет текст; с `reply_to` — ответом на сообщение. Пустая
        /// строка в ответ — принято ядром, иначе текст отказа. Так же
        /// отвечают и остальные действия ниже.
        #[qinvokable]
        fn send(self: Pin<&mut MessageListModel>, text: &QString, reply_to: &QString) -> QString;

        /// Заменяет текст своего сообщения.
        #[qinvokable]
        fn edit(self: Pin<&mut MessageListModel>, msg_id: &QString, text: &QString) -> QString;

        /// Удаляет сообщение у себя; `for_all` — ещё и просит собеседника.
        #[qinvokable]
        fn remove(self: Pin<&mut MessageListModel>, msg_id: &QString, for_all: bool) -> QString;

        /// Ставит свою реакцию; пустая строка снимает.
        #[qinvokable]
        fn react(self: Pin<&mut MessageListModel>, msg_id: &QString, emoji: &QString) -> QString;

        /// Недоставленное текстовое — отправить заново.
        #[qinvokable]
        fn resend(self: Pin<&mut MessageListModel>, msg_id: &QString) -> QString;

        /// Пересылает сообщение в другой чат.
        #[qinvokable]
        fn forward(self: Pin<&mut MessageListModel>, msg_id: &QString, to_chat: &QString) -> QString;

        /// Перечитывает показанное: для действий, о которых ядро событием
        /// не сообщает (принятие файла, отправка вложения).
        #[qinvokable]
        fn refresh(self: Pin<&mut MessageListModel>);

        /// Подгружает окно более ранних сообщений.
        #[qinvokable]
        #[cxx_name = "loadOlder"]
        fn load_older(self: Pin<&mut MessageListModel>);

        /// Человек дочитал чат до конца: отсюда уходит квитанция о прочтении.
        #[qinvokable]
        #[cxx_name = "markRead"]
        fn mark_read(self: Pin<&mut MessageListModel>);

        /// Строка сообщения в загруженном окне; -1 — его там нет.
        #[qinvokable]
        #[cxx_name = "rowOf"]
        fn row_of(self: &MessageListModel, msg_id: &QString) -> i32;

        #[qinvokable]
        #[cxx_override]
        fn data(self: &MessageListModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &MessageListModel) -> QHash_i32_QByteArray;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &MessageListModel, parent: &QModelIndex) -> i32;
    }

    unsafe extern "RustQt" {
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut MessageListModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut MessageListModel>);

        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(
            self: Pin<&mut MessageListModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        #[inherit]
        #[cxx_name = "endInsertRows"]
        unsafe fn end_insert_rows(self: Pin<&mut MessageListModel>);

        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(
            self: Pin<&mut MessageListModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        #[inherit]
        #[cxx_name = "endRemoveRows"]
        unsafe fn end_remove_rows(self: Pin<&mut MessageListModel>);

        #[inherit]
        fn index(
            self: &MessageListModel,
            row: i32,
            column: i32,
            parent: &QModelIndex,
        ) -> QModelIndex;

        #[inherit]
        #[qsignal]
        #[cxx_name = "dataChanged"]
        fn data_changed(
            self: Pin<&mut MessageListModel>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QVector_i32,
        );
    }

    impl cxx_qt::Threading for MessageListModel {}
    impl cxx_qt::Initialize for MessageListModel {}
}

use std::collections::HashMap;
use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QByteArray, QHash, QHashPair_i32_QByteArray, QModelIndex, QString, QVariant, QVector};
use ratatosk_ffi::{FfiDeliveryStatus, FfiEvent, FfiMessage};

use crate::{account, avatars, channels, data, markup, pairings, prefs, voice};

/// `Qt::UserRole`: роли модели начинаются с него.
const USER_ROLE: i32 = 0x0100;

fn roles(names: &[&str]) -> QHash<QHashPair_i32_QByteArray> {
    let mut roles = QHash::<QHashPair_i32_QByteArray>::default();
    for (at, name) in names.iter().enumerate() {
        roles.insert(USER_ROLE + at as i32, QByteArray::from(*name));
    }
    roles
}

fn text(value: &str) -> QVariant {
    QVariant::from(&QString::from(value))
}

// --- Аккаунты на экране входа ------------------------------------------------

const ACCOUNT_ROLES: [&str; 4] = ["accountId", "label", "createdMs", "companion"];

/// Строка экрана входа: аккаунт из реестра или запомненное сопряжение
/// второго экрана.
struct AccountRow {
    id: String,
    label: String,
    created_ms: u64,
    companion: bool,
}

#[derive(Default)]
pub struct AccountListModelRust {
    rows: Vec<AccountRow>,
}

fn load_accounts() -> Vec<AccountRow> {
    let mut rows: Vec<AccountRow> = account::accounts()
        .into_iter()
        .map(|account| AccountRow {
            id: account::to_hex(&account.id),
            label: account.label,
            created_ms: account.created_ms,
            companion: false,
        })
        .collect();
    rows.extend(pairings::ids().into_iter().filter_map(|id| {
        let pairing = pairings::get(&id)?;
        Some(AccountRow { id, label: pairing.phone_name, created_ms: 0, companion: true })
    }));
    rows
}

impl cxx_qt::Initialize for qobject::AccountListModel {
    fn initialize(self: Pin<&mut Self>) {
        self.refresh();
    }
}

impl qobject::AccountListModel {
    pub fn refresh(mut self: Pin<&mut Self>) {
        unsafe {
            self.as_mut().begin_reset_model();
            self.as_mut().rust_mut().rows = load_accounts();
            self.as_mut().end_reset_model();
        }
    }

    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(row) = self.rows.get(index.row() as usize) else {
            return QVariant::default();
        };
        match role - USER_ROLE {
            0 => text(&row.id),
            1 => text(&row.label),
            2 => QVariant::from(&(row.created_ms as f64)),
            3 => QVariant::from(&row.companion),
            _ => QVariant::default(),
        }
    }

    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        roles(&ACCOUNT_ROLES)
    }

    pub fn row_count(&self, _parent: &QModelIndex) -> i32 {
        self.rows.len() as i32
    }
}

// --- Контакты ----------------------------------------------------------------

const CONTACT_ROLES: [&str; 6] = ["chatId", "peerIk", "name", "verified", "online", "avatar"];

struct ContactRow {
    chat_id: String,
    peer_ik: String,
    name: String,
    verified: bool,
    online: bool,
    avatar: String,
}

#[derive(Default)]
pub struct ContactListModelRust {
    rows: Vec<ContactRow>,
}

fn load_contacts() -> Vec<ContactRow> {
    let mut rows: Vec<ContactRow> = data::contacts()
        .into_iter()
        .map(|contact| ContactRow {
            chat_id: account::to_hex(&contact.chat_id),
            peer_ik: account::to_hex(&contact.peer_ik),
            avatar: if contact.has_avatar {
                avatars::of_contact(&contact.peer_ik)
            } else {
                String::new()
            },
            name: contact.local_name.unwrap_or(contact.display_name),
            verified: contact.verified,
            online: contact.seen_on_lan,
        })
        .collect();
    rows.sort_by_cached_key(|row| row.name.to_lowercase());
    rows
}

impl cxx_qt::Initialize for qobject::ContactListModel {
    fn initialize(mut self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| {
            if matches!(event, FfiEvent::FileProgress { .. } | FfiEvent::FileSending { .. }) {
                return true;
            }
            qt_thread.queue(|model| model.refresh()).is_ok()
        });
        self.as_mut().refresh();
    }
}

impl qobject::ContactListModel {
    pub fn refresh(mut self: Pin<&mut Self>) {
        unsafe {
            self.as_mut().begin_reset_model();
            self.as_mut().rust_mut().rows = load_contacts();
            self.as_mut().end_reset_model();
        }
    }

    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(row) = self.rows.get(index.row() as usize) else {
            return QVariant::default();
        };
        match role - USER_ROLE {
            0 => text(&row.chat_id),
            1 => text(&row.peer_ik),
            2 => text(&row.name),
            3 => QVariant::from(&row.verified),
            4 => QVariant::from(&row.online),
            5 => text(&row.avatar),
            _ => QVariant::default(),
        }
    }

    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        roles(&CONTACT_ROLES)
    }

    pub fn row_count(&self, _parent: &QModelIndex) -> i32 {
        self.rows.len() as i32
    }
}

// --- Список чатов -----------------------------------------------------------

const CHAT_ROLES: [&str; 13] = [
    "chatId", "title", "preview", "wallMs", "group", "unread", "avatar", "joined", "kind", "inputState",
    "waiting", "waitingOffers", "signal",
];

struct ChatRow {
    chat_id: String,
    title: String,
    preview: String,
    /// Время последнего сообщения, а без сообщений — появления чата.
    wall_ms: u64,
    group: bool,
    avatar: String,
    /// Можно ли писать: из группы можно выйти, и переписка остаётся.
    joined: bool,
    /// contact, group или channel.
    kind: &'static str,
    /// Почему в канале закрыто поле ввода; у прочих чатов — ok.
    input_state: &'static str,
    /// Что показывать, пока канал не открылся, — слова ядра; пусто — ждать
    /// нечего.
    waiting: String,
    /// Предлагать ли «сообщить, когда откроется».
    waiting_offers: bool,
    /// Чем объяснить тишину в канале — слова ядра.
    signal: String,
}

#[derive(Default)]
pub struct ChatListModelRust {
    rows: Vec<ChatRow>,
    /// Непрочитанное по чатам. Живёт до выхода: ядро его не считает —
    /// что человек прочитал, знает только окно.
    unread: HashMap<String, u32>,
    active: String,
    /// О чём уже сказали уведомлением: события ядра могут прийти повторно.
    announced: std::collections::HashSet<String>,
}

fn load_chats() -> Vec<ChatRow> {
    if data::open().is_none() {
        return Vec::new();
    }
    // Строка под именем чата и время последнего сообщения. Полный клиент
    // берёт их из переписки, второй экран — из списка чатов телефона.
    let last = |chat_id: &Vec<u8>| -> Option<(String, u64)> {
        match data::last_message(chat_id) {
            // Вложение без подписи называется именем файла.
            Some(message) if message.body.is_empty() && !message.files.is_empty() => {
                Some((file_titles(&message.files), message.wall_ms))
            }
            Some(message) => Some((markup::to_plain(&message.body), message.wall_ms)),
            None => data::last_line(chat_id).map(|(text, wall_ms)| (markup::to_plain(&text), wall_ms)),
        }
    };

    let mut rows = Vec::new();
    for contact in data::contacts() {
        let (preview, wall_ms) = last(&contact.chat_id).unwrap_or((String::new(), contact.added_ms));
        rows.push(ChatRow {
            chat_id: account::to_hex(&contact.chat_id),
            title: contact.local_name.unwrap_or(contact.display_name),
            preview,
            wall_ms,
            group: false,
            avatar: if contact.has_avatar {
                avatars::of_contact(&contact.peer_ik)
            } else {
                String::new()
            },
            joined: true,
            kind: "contact",
            input_state: "ok",
            waiting: String::new(),
            waiting_offers: false,
            signal: String::new(),
        });
    }
    for group in data::groups() {
        let (preview, wall_ms) = last(&group.chat_id).unwrap_or((String::new(), group.created_ms));
        rows.push(ChatRow {
            chat_id: account::to_hex(&group.chat_id),
            title: if group.title.is_empty() && group.channel.is_some() {
                "Канал — его представление ещё не приехало".to_owned()
            } else {
                group.title
            },
            preview,
            wall_ms,
            group: true,
            avatar: if group.avatar_ms > 0 { avatars::of_group(&group.chat_id) } else { String::new() },
            joined: group.joined,
            kind: if group.channel.is_some() { "channel" } else { "group" },
            input_state: group.channel.as_ref().map_or("ok", channels::input_state),
            waiting: group
                .channel
                .as_ref()
                .and_then(|channel| channel.waiting.clone())
                .map(ratatosk_ffi::channel_waiting_text)
                .unwrap_or_default(),
            waiting_offers: group
                .channel
                .as_ref()
                .and_then(|channel| channel.waiting.clone())
                .is_some_and(ratatosk_ffi::channel_waiting_offers_a_notification),
            signal: group.channel.as_ref().map(channels::signal_text).unwrap_or_default(),
        });
    }
    rows.sort_by(|a, b| b.wall_ms.cmp(&a.wall_ms));
    rows
}

impl cxx_qt::Initialize for qobject::ChatListModel {
    fn initialize(mut self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| {
            match event {
                // Ход передачи файла списка не меняет, а сыплется часто.
                FfiEvent::FileProgress { .. } | FfiEvent::FileSending { .. } => true,
                FfiEvent::MessageReceived { chat_id, msg_id } => {
                    let (chat, msg_id) = (account::to_hex(chat_id), msg_id.clone());
                    qt_thread.queue(move |model| model.arrived(chat, msg_id)).is_ok()
                }
                FfiEvent::ChannelRequested { chat_id, who } => {
                    let (chat, who) = (account::to_hex(chat_id), who.clone());
                    qt_thread.queue(move |mut model| {
                        model.as_mut().requested(chat, who);
                        model.refresh();
                    }).is_ok()
                }
                FfiEvent::ReactionChanged { chat_id, msg_id, author_ik } => {
                    let (chat, msg_id, author) = (account::to_hex(chat_id), msg_id.clone(), author_ik.clone());
                    qt_thread.queue(move |mut model| {
                        model.as_mut().reacted(chat, msg_id, author);
                        model.refresh();
                    }).is_ok()
                }
                _ => qt_thread.queue(|model| model.refresh()).is_ok(),
            }
        });
        self.as_mut().refresh();
    }
}

impl qobject::ChatListModel {
    pub fn refresh(mut self: Pin<&mut Self>) {
        let rows = load_chats();
        self.as_mut().announce_opened(&rows);
        if data::open().is_none() {
            self.as_mut().rust_mut().unread.clear();
            self.as_mut().rust_mut().active.clear();
            self.as_mut().rust_mut().announced.clear();
        }
        // Сброс целиком: список короткий, а выбранный чат окно помнит само.
        unsafe {
            self.as_mut().begin_reset_model();
            self.as_mut().rust_mut().rows = rows;
            self.as_mut().end_reset_model();
        }
    }

    /// Пришло сообщение: чужое в чате, которого человек сейчас не видит, —
    /// непрочитанное.
    fn arrived(mut self: Pin<&mut Self>, chat: String, msg_id: Vec<u8>) {
        let message = data::message(&msg_id);
        let foreign = message.as_ref().is_some_and(|message| !message.mine);
        // Молчим, только когда человек и так это видит: окно в фокусе
        // и открыт именно этот чат.
        if foreign && self.active != chat {
            let count = {
                let mut this = self.as_mut().rust_mut();
                let count = this.unread.entry(chat.clone()).or_insert(0);
                *count += 1;
                *count
            };
            if self.as_mut().first_time(format!("msg:{}", account::to_hex(&msg_id))) {
                if let Some(message) = &message {
                    self.as_mut().announce_message(&chat, message, count);
                }
            }
        }
        self.refresh();
    }

    /// Канал, которого ждали, открылся. «Открылся» — состояние, а не
    /// событие: ядро о переходе не рассказывает, поэтому смотрим на сами
    /// каналы — у спрошенного пропало ожидание. Сказали — просьбу сняли.
    fn announce_opened(mut self: Pin<&mut Self>, rows: &[ChatRow]) {
        for row in rows.iter().filter(|row| row.kind == "channel" && row.waiting.is_empty()) {
            let key = channels::announce_key(&row.chat_id);
            if prefs::get(&key).is_none() {
                continue;
            }
            prefs::set(&key, None);
            // Человек смотрит прямо на этот канал: полоска ожидания у него
            // и так пропала.
            if self.active == row.chat_id {
                continue;
            }
            let (show_name, _) = Self::privacy();
            let body = if show_name && !row.title.is_empty() {
                format!("«{}» открылся — можно читать", row.title)
            } else {
                "Канал, которого вы ждали, открылся".to_owned()
            };
            self.as_mut().announce(
                QString::from(&format!("channel-open:{}", row.chat_id)),
                QString::from(&row.chat_id),
                QString::from("Канал открылся"),
                QString::from(&body),
            );
        }
    }

    /// Кто-то просится в канал. Сказать надо: заявка ждёт владельца сколько
    /// угодно, а отказа как ответа нет — не заметивший её молча отказывает.
    fn requested(self: Pin<&mut Self>, chat: String, who: Vec<u8>) {
        if self.active == chat {
            return;
        }
        let (show_name, _) = Self::privacy();
        let name = account::core().and_then(|core| {
            let id = account::from_hex(&chat)?;
            core.client.channel_requests(id).ok()?.into_iter().find(|request| request.who == who).map(|r| r.name)
        });
        let (title, _) = Self::chat_title(&chat);
        let body = match (show_name, name) {
            (true, Some(name)) if !title.is_empty() => format!("{name} просится в «{title}»"),
            _ => "Кто-то просится в канал".to_owned(),
        };
        // Один ключ на канал: вторая заявка заменяет уведомление.
        self.announce(
            QString::from(&format!("channel-request:{chat}")),
            QString::from(&chat),
            QString::from("Просятся в канал"),
            QString::from(&body),
        );
    }

    fn first_time(mut self: Pin<&mut Self>, key: String) -> bool {
        let mut this = self.as_mut().rust_mut();
        // Память о сказанном не растёт без конца.
        if this.announced.len() > 512 {
            this.announced.clear();
        }
        this.announced.insert(key)
    }

    /// Показывать ли имя и текст — прямо из настроек аккаунта.
    fn privacy() -> (bool, bool) {
        let Some(id) = data::id() else { return (true, true) };
        let on = |name: &str| prefs::get(&format!("{name}.{id}")).as_deref() != Some("0");
        (on("notify_name"), on("notify_text"))
    }

    /// Имя чата и группа ли это.
    fn chat_title(chat: &str) -> (String, bool) {
        let id = account::from_hex(chat).unwrap_or_default();
        if let Some(group) = data::groups().into_iter().find(|group| group.chat_id == id) {
            return (group.title, true);
        }
        let contact = data::contacts().into_iter().find(|contact| contact.chat_id == id);
        (contact.map(|contact| contact.local_name.unwrap_or(contact.display_name)).unwrap_or_default(), false)
    }

    fn announce_message(self: Pin<&mut Self>, chat: &str, message: &FfiMessage, count: u32) {
        let (show_name, show_text) = Self::privacy();
        let (title, group) = Self::chat_title(chat);
        let title = if show_name && !title.is_empty() { title } else { "Ratatosk".to_owned() };
        let mut body = if show_text {
            let line = quote_of(message).1;
            // В группе без имени автора текст непонятно чей.
            match &message.author {
                Some(author) if group && show_name && !author.is_empty() => format!("{author}: {line}"),
                _ => line,
            }
        } else {
            "Новое сообщение".to_owned()
        };
        if count > 1 {
            body = format!("{body}\n+{} ещё", count - 1);
        }
        self.announce(
            QString::from(&format!("chat:{chat}")),
            QString::from(chat),
            QString::from(&title),
            QString::from(&body),
        );
    }

    /// Кто-то отреагировал. Событие одно на постановку и на снятие, смайлика
    /// в нём нет — смотрим в само сообщение. Три отказа: чужое сообщение
    /// (в группе это шум на каждый смайлик каждого), реакции автора нет
    /// (её сняли), реакция своя.
    fn reacted(mut self: Pin<&mut Self>, chat: String, msg_id: Vec<u8>, author: Vec<u8>) {
        if self.active == chat {
            return;
        }
        let Some(message) = data::message(&msg_id).filter(|message| message.mine) else {
            return;
        };
        let Some(reaction) = message.reactions.iter().find(|reaction| reaction.author_ik == author && !reaction.mine)
        else {
            return;
        };
        let key = format!("reaction:{}:{}:{}", account::to_hex(&msg_id), account::to_hex(&author), reaction.emoji);
        if !self.as_mut().first_time(key) {
            return;
        }
        let (show_name, show_text) = Self::privacy();
        let who = data::contacts()
            .into_iter()
            .find(|contact| contact.peer_ik == author)
            .map(|contact| contact.local_name.unwrap_or(contact.display_name));
        let (chat_name, _) = Self::chat_title(&chat);
        let title = match (show_name, who) {
            (true, Some(who)) => who,
            (true, None) if !chat_name.is_empty() => chat_name,
            _ => "Ratatosk".to_owned(),
        };
        let body = if show_text {
            format!("{} на: {}", reaction.emoji, quote_of(&message).1)
        } else {
            format!("Реакция {}", reaction.emoji)
        };
        self.announce(
            QString::from(&format!("reaction:{chat}")),
            QString::from(&chat),
            QString::from(&title),
            QString::from(&body),
        );
    }

    pub fn set_active(mut self: Pin<&mut Self>, chat_id: &QString) {
        let chat = chat_id.to_string();
        let had_unread = self.as_mut().rust_mut().unread.remove(&chat).is_some();
        self.as_mut().rust_mut().active = chat;
        if had_unread {
            self.refresh();
        }
    }

    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(row) = self.rows.get(index.row() as usize) else {
            return QVariant::default();
        };
        match role - USER_ROLE {
            0 => text(&row.chat_id),
            1 => text(&row.title),
            2 => text(&row.preview),
            3 => QVariant::from(&(row.wall_ms as f64)),
            4 => QVariant::from(&row.group),
            5 => QVariant::from(&(self.unread.get(&row.chat_id).copied().unwrap_or(0) as i32)),
            6 => text(&row.avatar),
            7 => QVariant::from(&row.joined),
            8 => text(row.kind),
            9 => text(row.input_state),
            10 => text(&row.waiting),
            11 => QVariant::from(&row.waiting_offers),
            12 => text(&row.signal),
            _ => QVariant::default(),
        }
    }

    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        roles(&CHAT_ROLES)
    }

    pub fn row_count(&self, _parent: &QModelIndex) -> i32 {
        self.rows.len() as i32
    }
}

// --- Сообщения чата ---------------------------------------------------------

const MESSAGE_ROLES: [&str; 21] = [
    "msgId", "body", "html", "htmlOpen", "mine", "author", "startsRun", "wallMs", "prevWallMs",
    "status", "edited", "forwarded", "reactions", "replyId", "replyAuthor", "replyText", "files",
    "canEdit", "card", "plain", "outside",
];

/// Сколько последних сообщений показывает открытый чат.
const FIRST_PAGE: usize = 100;
/// Сколько сообщений тянуть за раз назад: экран прокручивают, а не листают.
const OLDER_PAGE: u32 = 50;

/// Сообщение вместе с тем, что для показа считается один раз, а не на
/// каждый кадр прокрутки.
struct MessageRow {
    raw: FfiMessage,
    html: String,
    /// Тот же текст с открытыми спойлерами; пусто — спойлеров нет.
    html_open: String,
    /// Реакции по смайликам: «смайлик, табуляция, сколько, табуляция,
    /// 1 — среди них моя», строками.
    reactions: String,
    /// Кого и что цитирует: автор (пусто — собеседник, «\u{1}» — я) и строка
    /// текста. `None` у цитаты — сообщение недоступно.
    reply: Option<Option<(String, String)>>,
}

impl MessageRow {
    /// Показывалась бы строка так же. У сообщения ядра сравнения нет —
    /// сравниваем его запись целиком: статус, правка, реакции, файлы.
    fn same_as(&self, other: &Self) -> bool {
        self.reply == other.reply && format!("{:?}", self.raw) == format!("{:?}", other.raw)
    }
}

#[derive(Default)]
pub struct MessageListModelRust {
    chat_id: QString,
    at_start: bool,
    chat: Option<Vec<u8>>,
    rows: Vec<MessageRow>,
    /// Докуда уже отметили прочитанным: повторы в ядро не уходят.
    marked_read: Option<Vec<u8>>,
}

fn status_name(status: Option<FfiDeliveryStatus>) -> &'static str {
    match status {
        Some(FfiDeliveryStatus::Undeliverable) => "undeliverable",
        Some(FfiDeliveryStatus::Pending) => "pending",
        Some(FfiDeliveryStatus::Waiting) => "waiting",
        Some(FfiDeliveryStatus::Sent) => "sent",
        Some(FfiDeliveryStatus::Delivered) => "delivered",
        Some(FfiDeliveryStatus::Read) => "read",
        None => "",
    }
}

fn reaction_chips(message: &FfiMessage) -> String {
    // В порядке первого появления: смайлики не прыгают, когда меняется счёт.
    let mut chips: Vec<(&str, u32, bool)> = Vec::new();
    for reaction in &message.reactions {
        match chips.iter_mut().find(|chip| chip.0 == reaction.emoji) {
            Some(chip) => {
                chip.1 += 1;
                chip.2 |= reaction.mine;
            }
            None => chips.push((&reaction.emoji, 1, reaction.mine)),
        }
    }
    chips
        .iter()
        .map(|(emoji, count, mine)| format!("{emoji}\t{count}\t{}", u8::from(*mine)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Вложения одной строкой — для списка чатов и цитаты. Запись называется
/// своим видом: сырое «12345.voice.ogg» человеку не показывается нигде.
fn file_titles(files: &[ratatosk_ffi::FfiFile]) -> String {
    files
        .iter()
        .map(|file| {
            if voice::voice_duration(&file.name).is_some() {
                "🎤 Голосовое".to_owned()
            } else if voice::video_duration(&file.name).is_some() {
                "🎬 Видеосообщение".to_owned()
            } else {
                format!("📎 {}", file.name)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Что показать в цитате: автор и строка текста.
fn quote_of(message: &FfiMessage) -> (String, String) {
    let author = if message.mine {
        "\u{1}".to_owned()
    } else {
        message.author.clone().unwrap_or_default()
    };
    let text = if message.body.is_empty() && !message.files.is_empty() {
        file_titles(&message.files)
    } else {
        markup::to_plain(&message.body)
    };
    (author, text)
}

/// Строит строки. `known` — уже показанные: разметка сообщения, чей текст
/// не менялся, берётся у них, а не разбирается заново. Перечитывание идёт
/// на каждое событие, и в длинной переписке разбор всех сообщений подряд
/// на слабой машине заметен.
fn build_rows(messages: Vec<FfiMessage>, known: &[MessageRow]) -> Vec<MessageRow> {
    let known: HashMap<&[u8], &MessageRow> = known.iter().map(|row| (row.raw.msg_id.as_slice(), row)).collect();
    let quotes: HashMap<Vec<u8>, (String, String)> = messages
        .iter()
        .filter(|message| messages.iter().any(|other| other.reply_to.as_ref() == Some(&message.msg_id)))
        .map(|message| (message.msg_id.clone(), quote_of(message)))
        .collect();
    messages
        .into_iter()
        .map(|raw| {
            let reply = raw.reply_to.as_ref().map(|id| {
                quotes.get(id).cloned().or_else(|| {
                    // Цитата за пределами загруженного окна — из базы.
                    data::message(id).map(|message| quote_of(&message))
                })
            });
            let (html, html_open) = match known.get(raw.msg_id.as_slice()).filter(|old| old.raw.body == raw.body) {
                Some(old) => (old.html.clone(), old.html_open.clone()),
                None => (
                    markup::to_html(&raw.body, false),
                    if markup::has_spoiler(&raw.body) { markup::to_html(&raw.body, true) } else { String::new() },
                ),
            };
            MessageRow {
                html,
                html_open,
                reactions: reaction_chips(&raw),
                reply,
                raw,
            }
        })
        .collect()
}

impl cxx_qt::Initialize for qobject::MessageListModel {
    fn initialize(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| {
            // Файл собрался — в сообщении он всё ещё «не целиком»: запись
            // о нём — снимок. Без перечитывания «Открыть» и «Сохранить»
            // появлялись бы только после повторного входа в чат.
            let file_settled = match event {
                FfiEvent::FileProgress { received, total, .. } => received >= total,
                FfiEvent::FileGone { .. } => true,
                _ => false,
            };
            let about_messages = file_settled
                || matches!(
                    event,
                    FfiEvent::MessageReceived { .. }
                        | FfiEvent::StatusChanged { .. }
                        | FfiEvent::MessagesDeleted { .. }
                        | FfiEvent::MessageEdited { .. }
                        | FfiEvent::ReactionChanged { .. }
                );
            if !about_messages {
                return true;
            }
            qt_thread.queue(|model| model.reload()).is_ok()
        });
    }
}

/// Ответ действия окну: пусто — принято, иначе текст отказа.
fn verdict<E: std::fmt::Display>(result: Result<(), E>) -> QString {
    match result {
        Ok(()) => QString::default(),
        Err(error) => QString::from(&error.to_string()),
    }
}

impl qobject::MessageListModel {
    pub fn open(mut self: Pin<&mut Self>, chat_id: &QString) {
        let chat = account::from_hex(&chat_id.to_string()).filter(|chat| !chat.is_empty());
        unsafe {
            self.as_mut().begin_reset_model();
            self.as_mut().rust_mut().chat = chat;
            self.as_mut().rust_mut().rows = Vec::new();
            self.as_mut().end_reset_model();
        }
        self.as_mut().rust_mut().marked_read = None;
        self.as_mut().rust_mut().chat_id = chat_id.clone();
        self.as_mut().chat_id_changed();
        self.as_mut().set_at_start(false);
        self.reload();
    }

    fn set_at_start(mut self: Pin<&mut Self>, at_start: bool) {
        if self.at_start != at_start {
            self.as_mut().rust_mut().at_start = at_start;
            self.at_start_changed();
        }
    }

    /// Открытый чат — или текст отказа для окна.
    fn target(&self) -> Result<Vec<u8>, QString> {
        match (data::open(), self.chat.clone()) {
            (Some(_), Some(chat)) => Ok(chat),
            _ => Err(QString::from("чат не открыт")),
        }
    }

    fn id(msg_id: &QString) -> Result<Vec<u8>, QString> {
        account::from_hex(&msg_id.to_string())
            .filter(|id| !id.is_empty())
            .ok_or_else(|| QString::from("неверный идентификатор сообщения"))
    }

    // Своё сообщение в список приведёт событие ядра, а не эти функции:
    // так в окне не появится то, чего ядро не приняло.

    pub fn send(self: Pin<&mut Self>, text: &QString, reply_to: &QString) -> QString {
        let chat = match self.target() {
            Ok(chat) => chat,
            Err(refusal) => return refusal,
        };
        match account::from_hex(&reply_to.to_string()).filter(|id| !id.is_empty()) {
            Some(reply_to) => verdict(data::reply(chat, reply_to, text.to_string())),
            None => verdict(data::send_text(chat, text.to_string())),
        }
    }

    pub fn edit(self: Pin<&mut Self>, msg_id: &QString, text: &QString) -> QString {
        match (self.target(), Self::id(msg_id)) {
            (Ok(chat), Ok(id)) => verdict(data::edit_message(chat, id, text.to_string())),
            (Err(refusal), _) | (_, Err(refusal)) => refusal,
        }
    }

    pub fn remove(self: Pin<&mut Self>, msg_id: &QString, for_all: bool) -> QString {
        match (self.target(), Self::id(msg_id)) {
            (Ok(chat), Ok(id)) if for_all => verdict(data::retract_messages(chat, vec![id])),
            (Ok(chat), Ok(id)) => verdict(data::delete_messages(chat, vec![id])),
            (Err(refusal), _) | (_, Err(refusal)) => refusal,
        }
    }

    pub fn react(self: Pin<&mut Self>, msg_id: &QString, emoji: &QString) -> QString {
        let emoji = Some(emoji.to_string()).filter(|emoji| !emoji.is_empty());
        match (self.target(), Self::id(msg_id)) {
            (Ok(chat), Ok(id)) => verdict(data::set_reaction(chat, id, emoji)),
            (Err(refusal), _) | (_, Err(refusal)) => refusal,
        }
    }

    /// Повтора в ядре нет: прежнее удаляется у себя, тот же текст уходит
    /// с той же цитатой. Простой повтор рядом с недоставленным давал бы
    /// дубль. Вложения так не повторить — путей к исходным файлам нет.
    pub fn resend(self: Pin<&mut Self>, msg_id: &QString) -> QString {
        let (chat, id) = match (self.target(), Self::id(msg_id)) {
            (Ok(target), Ok(id)) => (target, id),
            (Err(refusal), _) | (_, Err(refusal)) => return refusal,
        };
        let Some(row) = self.rows.iter().find(|row| row.raw.msg_id == id) else {
            return QString::from("сообщение не найдено");
        };
        if !row.raw.files.is_empty() || row.raw.body.trim().is_empty() {
            return QString::from("повторить можно только текст");
        }
        let (body, reply_to) = (row.raw.body.clone(), row.raw.reply_to.clone());
        if let Err(error) = data::delete_messages(chat.clone(), vec![id]) {
            return QString::from(&error);
        }
        match reply_to {
            Some(reply_to) => verdict(data::reply(chat, reply_to, body)),
            None => verdict(data::send_text(chat, body)),
        }
    }

    pub fn forward(self: Pin<&mut Self>, msg_id: &QString, to_chat: &QString) -> QString {
        let (Some(_), Ok(id)) = (data::open(), Self::id(msg_id)) else {
            return QString::from("сообщение не найдено");
        };
        let Some(to_chat) = account::from_hex(&to_chat.to_string()).filter(|chat| !chat.is_empty()) else {
            return QString::from("чат не выбран");
        };
        verdict(data::forward_messages(to_chat, vec![id]))
    }

    /// Перечитать по просьбе окна. В отличие от перечитывания по событию,
    /// объявляет изменёнными все строки: зовут его как раз тогда, когда
    /// сменилось то, чего в записи сообщения нет (контакт из карточки
    /// добавлен, файл принят).
    pub fn refresh(mut self: Pin<&mut Self>) {
        self.as_mut().reload();
        let count = self.rows.len();
        self.touch(0, count.saturating_sub(1));
    }

    pub fn load_older(mut self: Pin<&mut Self>) {
        if self.at_start {
            return;
        }
        let Ok(chat) = self.target() else { return };
        let Some(anchor) = self.rows.first().map(|row| row.raw.msg_id.clone()) else { return };
        let older = data::messages_before(&chat, anchor, OLDER_PAGE);
        // Окна накладываются: одно и то же сообщение дважды показать нельзя.
        let older: Vec<FfiMessage> = older
            .into_iter()
            .filter(|message| !self.rows.iter().any(|row| row.raw.msg_id == message.msg_id))
            .collect();
        if older.is_empty() {
            // Пусто — начало переписки либо якоря больше нет; и то и другое
            // значит «листать не от чего».
            return self.set_at_start(true);
        }
        let mut rows = build_rows(older, &[]);
        let inserted = rows.len();
        let parent = QModelIndex::default();
        unsafe {
            self.as_mut().begin_insert_rows(&parent, 0, inserted as i32 - 1);
            rows.append(&mut self.as_mut().rust_mut().rows);
            self.as_mut().rust_mut().rows = rows;
            self.as_mut().end_insert_rows();
        }
        // Сменилась одна строка — прежняя первая: у неё теперь есть сосед
        // сверху (граница дня, «первое в серии»). Остальных не трогаем:
        // объявить изменёнными все — значит заново разложить текст во всех
        // строках на экране посреди прокрутки.
        self.touch(inserted, inserted);
    }

    pub fn mark_read(mut self: Pin<&mut Self>) {
        let Ok(chat) = self.target() else { return };
        // Квитанция — про сообщения собеседника: своё дочитывать нечего.
        let Some(up_to) = self.rows.iter().rev().find(|row| !row.raw.mine).map(|row| row.raw.msg_id.clone()) else {
            return;
        };
        if self.marked_read.as_ref() == Some(&up_to) {
            return;
        }
        if data::mark_read(chat, up_to.clone()).is_ok() {
            self.as_mut().rust_mut().marked_read = Some(up_to);
        }
    }

    pub fn row_of(&self, msg_id: &QString) -> i32 {
        let Some(id) = account::from_hex(&msg_id.to_string()) else { return -1 };
        self.rows.iter().position(|row| row.raw.msg_id == id).map_or(-1, |at| at as i32)
    }

    /// Говорит списку, что строки с `from` по `to` сменились: статус,
    /// правка, реакции, а у соседа — «первое в серии» и граница дня.
    fn touch(mut self: Pin<&mut Self>, from: usize, to: usize) {
        if from >= self.rows.len() {
            return;
        }
        let parent = QModelIndex::default();
        let first = self.index(from as i32, 0, &parent);
        let last = self.index(to.min(self.rows.len() - 1) as i32, 0, &parent);
        self.as_mut().data_changed(&first, &last, &QVector::<i32>::default());
    }

    /// Перечитывает окно сообщений и меняет в модели только то, что
    /// изменилось: удалённое уходит строками, дописанное в конец строками
    /// вставляется, и список на экране не теряет места, на котором стоял.
    fn reload(mut self: Pin<&mut Self>) {
        let Ok(chat) = self.target() else { return };
        // Столько же, сколько показано: список не сжимается, пока человек
        // листает историю, и удалённое действительно исчезает.
        let limit = self.rows.len().max(FIRST_PAGE);
        let mut fresh = build_rows(data::messages(&chat, limit as u32), &self.rows);
        let parent = QModelIndex::default();
        // Что сменилось на самом деле: объявлять изменёнными все строки
        // на каждое событие — значит заново раскладывать текст на всём экране.
        let mut touched: Vec<usize> = Vec::new();

        // Окно ядра считается от конца: с новым сообщением оно сдвигается,
        // и самое раннее из показанного может в него не попасть. Такие
        // строки не удалены — они просто за краем окна.
        let window_start = fresh.first().map(|row| (row.raw.wall_ms, row.raw.msg_id.clone()));
        let fresh_ids: std::collections::HashSet<Vec<u8>> =
            fresh.iter().map(|row| row.raw.msg_id.clone()).collect();
        let before_window = |row: &MessageRow| {
            window_start.as_ref().is_some_and(|(wall_ms, _)| row.raw.wall_ms < *wall_ms)
        };
        let gone: Vec<usize> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !fresh_ids.contains(&row.raw.msg_id) && !before_window(row))
            .map(|(at, _)| at)
            .collect();
        for at in gone.into_iter().rev() {
            unsafe {
                self.as_mut().begin_remove_rows(&parent, at as i32, at as i32);
                self.as_mut().rust_mut().rows.remove(at);
                self.as_mut().end_remove_rows();
            }
            // Строка, вставшая на место удалённой, получила другого соседа.
            for moved in touched.iter_mut().filter(|moved| **moved > at) {
                *moved -= 1;
            }
            touched.push(at);
        }

        // Оставшееся должно лечь на свежее окно без перестановок: раннее,
        // что за краем окна, остаётся как было, дальше — строка в строку.
        let kept = self.rows.iter().take_while(|row| !fresh_ids.contains(&row.raw.msg_id)).count();
        // После удаления окно той же длины захватывает сообщения раньше
        // показанных: они встают в начало.
        let lead = self
            .rows
            .get(kept)
            .and_then(|first| fresh.iter().position(|row| row.raw.msg_id == first.raw.msg_id))
            .unwrap_or(0);
        let known = self.rows.len();
        let aligned = known > kept
            && (lead == 0 || kept == 0)
            && fresh.len() - lead >= known - kept
            && self.rows[kept..].iter().zip(&fresh[lead..]).all(|(old, new)| old.raw.msg_id == new.raw.msg_id);
        if !aligned {
            unsafe {
                self.as_mut().begin_reset_model();
                self.as_mut().rust_mut().rows = fresh;
                self.as_mut().end_reset_model();
            }
            return;
        }

        if lead > 0 {
            let mut earlier: Vec<MessageRow> = fresh.drain(..lead).collect();
            unsafe {
                self.as_mut().begin_insert_rows(&parent, 0, lead as i32 - 1);
                earlier.append(&mut self.as_mut().rust_mut().rows);
                self.as_mut().rust_mut().rows = earlier;
                self.as_mut().end_insert_rows();
            }
            for moved in &mut touched {
                *moved += lead;
            }
            touched.push(lead);
        }
        let known = self.rows.len();
        // Откуда в списке начинается то, что покрыто свежим окном.
        let start = kept + lead;
        let added = fresh.split_off(known - start);
        for (offset, (old, new)) in self.as_mut().rust_mut().rows[start..].iter_mut().zip(fresh).enumerate() {
            if !old.same_as(&new) {
                // И следующая: «первое в серии» и граница дня у неё зависят
                // от этой.
                touched.extend([start + offset, start + offset + 1]);
            }
            *old = new;
        }
        if !added.is_empty() {
            unsafe {
                self.as_mut().begin_insert_rows(&parent, known as i32, (known + added.len()) as i32 - 1);
                self.as_mut().rust_mut().rows.extend(added);
                self.as_mut().end_insert_rows();
            }
        }
        touched.sort_unstable();
        touched.dedup();
        for at in touched {
            self.as_mut().touch(at, at);
        }
    }

    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let at = index.row() as usize;
        let Some(row) = self.rows.get(at) else {
            return QVariant::default();
        };
        let raw = &row.raw;
        let previous = at.checked_sub(1).and_then(|at| self.rows.get(at)).map(|row| &row.raw);
        match role - USER_ROLE {
            0 => text(&account::to_hex(&raw.msg_id)),
            1 => text(&raw.body),
            2 => text(&row.html),
            3 => text(&row.html_open),
            4 => QVariant::from(&raw.mine),
            5 => text(raw.author.as_deref().unwrap_or_default()),
            // Предыдущее сообщение от другого автора — показать имя.
            6 => QVariant::from(&previous.is_none_or(|previous| {
                previous.mine != raw.mine || previous.author_ik != raw.author_ik
            })),
            7 => QVariant::from(&(raw.wall_ms as f64)),
            8 => QVariant::from(&(previous.map_or(0, |previous| previous.wall_ms) as f64)),
            9 => text(status_name(raw.status)),
            10 => QVariant::from(&raw.edited_at_ms.is_some()),
            11 => QVariant::from(&raw.forwarded),
            12 => text(&row.reactions),
            13 => text(&raw.reply_to.as_deref().map(account::to_hex).unwrap_or_default()),
            14 => text(row.reply.as_ref().and_then(|quote| quote.as_ref()).map_or("", |quote| &quote.0)),
            // Цитата есть, а сообщения нет — «\u{1}»: окно скажет «недоступно».
            15 => text(match &row.reply {
                Some(Some(quote)) => &quote.1,
                Some(None) => "\u{1}",
                None => "",
            }),
            // Вложения строками: идентификатор, имя, размер, 1 — входящее,
            // 1 — принято, 1 — получено целиком, получено кусков, всего
            // кусков, 1 — есть превью.
            16 => text(
                &raw.files
                    .iter()
                    .map(|file| {
                        format!(
                            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            account::to_hex(&file.file_id),
                            // Табуляция и перевод строки в имени сломали бы разбор.
                            file.name.replace(['\t', '\n'], " "),
                            file.size_bytes,
                            u8::from(file.incoming),
                            u8::from(file.accepted),
                            u8::from(file.complete),
                            file.received_chunks,
                            file.chunk_total,
                            u8::from(file.has_preview),
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            17 => QVariant::from(&(raw.mine
                && !raw.body.is_empty()
                && now_ms().saturating_sub(raw.wall_ms) < ratatosk_ffi::max_edit_age_ms())),
            // Карточка человека строками: имя, отпечаток, 1 — уже в контактах,
            // 1 — это я, чат с ним (первые 16 байт ключа).
            18 => text(&raw.shared_contact.as_ref().map_or(String::new(), |card| {
                format!(
                    "{}\n{}\n{}\n{}\n{}",
                    card.display_name.replace('\n', " "),
                    card.fingerprint.replace('\n', " "),
                    u8::from(card.already_known),
                    u8::from(card.mine),
                    card.peer_ik.get(..16).map(account::to_hex).unwrap_or_default(),
                )
            })),
            // Строка для цитаты и поля ответа: без разметки, спойлер закрыт.
            19 => text(&quote_of(raw).1),
            // До владельца канала это не доехало. Не «удалили» и не
            // «подделка»: пришедший завтра этого просто не увидит.
            20 => QVariant::from(&(raw.in_the_channel == Some(false))),
            _ => QVariant::default(),
        }
    }

    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        roles(&MESSAGE_ROLES)
    }

    pub fn row_count(&self, _parent: &QModelIndex) -> i32 {
        self.rows.len() as i32
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}
