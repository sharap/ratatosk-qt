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

    // --- Список чатов -------------------------------------------------------

    extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        type ChatListModel = super::ChatListModelRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut ChatListModel>);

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
        type MessageListModel = super::MessageListModelRust;

        /// Открывает чат; пустая строка закрывает.
        #[qinvokable]
        fn open(self: Pin<&mut MessageListModel>, chat_id: &QString);

        /// Отправляет текст. Пустая строка — принято ядром, иначе отказ.
        #[qinvokable]
        fn send(self: Pin<&mut MessageListModel>, text: &QString) -> QString;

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

use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QByteArray, QHash, QHashPair_i32_QByteArray, QModelIndex, QString, QVariant, QVector};
use ratatosk_ffi::{FfiAccount, FfiDeliveryStatus, FfiEvent, FfiMessage};

use crate::account;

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

const ACCOUNT_ROLES: [&str; 3] = ["accountId", "label", "createdMs"];

#[derive(Default)]
pub struct AccountListModelRust {
    rows: Vec<FfiAccount>,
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
            self.as_mut().rust_mut().rows = account::accounts();
            self.as_mut().end_reset_model();
        }
    }

    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(row) = self.rows.get(index.row() as usize) else {
            return QVariant::default();
        };
        match role - USER_ROLE {
            0 => text(&account::to_hex(&row.id)),
            1 => text(&row.label),
            2 => QVariant::from(&(row.created_ms as f64)),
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

// --- Список чатов -----------------------------------------------------------

const CHAT_ROLES: [&str; 5] = ["chatId", "title", "preview", "wallMs", "group"];

struct ChatRow {
    chat_id: String,
    title: String,
    preview: String,
    /// Время последнего сообщения, а без сообщений — появления чата.
    wall_ms: u64,
    group: bool,
}

#[derive(Default)]
pub struct ChatListModelRust {
    rows: Vec<ChatRow>,
}

fn load_chats() -> Vec<ChatRow> {
    let Some(core) = account::core() else { return Vec::new() };
    let client = &core.client;
    let last = |chat_id: &Vec<u8>| -> Option<FfiMessage> {
        client.messages(chat_id.clone(), 1).ok()?.pop()
    };
    let preview = |message: &Option<FfiMessage>| -> String {
        match message {
            Some(message) if message.body.is_empty() && !message.files.is_empty() => {
                "Вложение".to_owned()
            }
            Some(message) => message.body.lines().next().unwrap_or_default().to_owned(),
            None => String::new(),
        }
    };

    let mut rows = Vec::new();
    for contact in client.contacts().unwrap_or_default() {
        let message = last(&contact.chat_id);
        rows.push(ChatRow {
            chat_id: account::to_hex(&contact.chat_id),
            title: contact.local_name.unwrap_or(contact.display_name),
            preview: preview(&message),
            wall_ms: message.map_or(contact.added_ms, |message| message.wall_ms),
            group: false,
        });
    }
    for group in client.groups().unwrap_or_default() {
        let message = last(&group.chat_id);
        rows.push(ChatRow {
            chat_id: account::to_hex(&group.chat_id),
            title: group.title,
            preview: preview(&message),
            wall_ms: message.map_or(group.created_ms, |message| message.wall_ms),
            group: true,
        });
    }
    rows.sort_by(|a, b| b.wall_ms.cmp(&a.wall_ms));
    rows
}

impl cxx_qt::Initialize for qobject::ChatListModel {
    fn initialize(mut self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| {
            // Ход передачи файла списка не меняет, а сыплется часто.
            if matches!(event, FfiEvent::FileProgress { .. } | FfiEvent::FileSending { .. }) {
                return true;
            }
            qt_thread.queue(|model| model.refresh()).is_ok()
        });
        self.as_mut().refresh();
    }
}

impl qobject::ChatListModel {
    pub fn refresh(mut self: Pin<&mut Self>) {
        let rows = load_chats();
        // Сброс целиком: список короткий, а выбранный чат окно помнит само.
        unsafe {
            self.as_mut().begin_reset_model();
            self.as_mut().rust_mut().rows = rows;
            self.as_mut().end_reset_model();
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

const MESSAGE_ROLES: [&str; 6] = ["body", "mine", "author", "wallMs", "status", "edited"];

/// Сколько последних сообщений держит окно. Листания назад в пробе нет.
const WINDOW: u32 = 300;

#[derive(Default)]
pub struct MessageListModelRust {
    chat_id: QString,
    chat: Option<Vec<u8>>,
    rows: Vec<FfiMessage>,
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

impl cxx_qt::Initialize for qobject::MessageListModel {
    fn initialize(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        account::subscribe(move |event| {
            let about_messages = matches!(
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

impl qobject::MessageListModel {
    pub fn open(mut self: Pin<&mut Self>, chat_id: &QString) {
        let chat = account::from_hex(&chat_id.to_string()).filter(|chat| !chat.is_empty());
        unsafe {
            self.as_mut().begin_reset_model();
            self.as_mut().rust_mut().chat = chat;
            self.as_mut().rust_mut().rows = Vec::new();
            self.as_mut().end_reset_model();
        }
        self.as_mut().rust_mut().chat_id = chat_id.clone();
        self.as_mut().chat_id_changed();
        self.reload();
    }

    pub fn send(self: Pin<&mut Self>, text: &QString) -> QString {
        let (Some(core), Some(chat)) = (account::core(), self.chat.clone()) else {
            return QString::from("чат не открыт");
        };
        // Своё сообщение в список приведёт событие ядра, а не эта функция:
        // так в окне не появится то, чего ядро не приняло.
        match core.client.send_text(chat, text.to_string()) {
            Ok(()) => QString::default(),
            Err(error) => QString::from(&error.to_string()),
        }
    }

    /// Перечитывает окно сообщений и меняет в модели только то, что
    /// изменилось: дописанное в конец вставляется строками, и список
    /// на экране не теряет места, на котором стоял.
    fn reload(mut self: Pin<&mut Self>) {
        let (Some(core), Some(chat)) = (account::core(), self.chat.clone()) else {
            return;
        };
        let Ok(fresh) = core.client.messages(chat, WINDOW) else {
            return;
        };

        let known = self.rows.len();
        let grown = fresh.len() >= known
            && self.rows.iter().zip(&fresh).all(|(old, new)| old.msg_id == new.msg_id);
        if !grown {
            unsafe {
                self.as_mut().begin_reset_model();
                self.as_mut().rust_mut().rows = fresh;
                self.as_mut().end_reset_model();
            }
            return;
        }

        let parent = QModelIndex::default();
        if fresh.len() > known {
            unsafe {
                self.as_mut().begin_insert_rows(&parent, known as i32, fresh.len() as i32 - 1);
                self.as_mut().rust_mut().rows = fresh;
                self.as_mut().end_insert_rows();
            }
        } else {
            self.as_mut().rust_mut().rows = fresh;
        }
        // Статус, правка и реакции прежних строк могли смениться.
        if known > 0 {
            let first = self.index(0, 0, &parent);
            let last = self.index(known as i32 - 1, 0, &parent);
            self.as_mut().data_changed(&first, &last, &QVector::<i32>::default());
        }
    }

    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(row) = self.rows.get(index.row() as usize) else {
            return QVariant::default();
        };
        match role - USER_ROLE {
            0 => text(&row.body),
            1 => QVariant::from(&row.mine),
            2 => text(row.author.as_deref().unwrap_or_default()),
            3 => QVariant::from(&(row.wall_ms as f64)),
            4 => text(status_name(row.status)),
            5 => QVariant::from(&row.edited_at_ms.is_some()),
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
