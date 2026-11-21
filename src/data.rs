//! Запросы и команды, которые умеют оба вида открытого аккаунта: полный
//! клиент и второй экран телефона.
//!
//! Модели окна ходят сюда, а не к ядру напрямую, — и не знают, кто отвечает.
//! Здесь только общее. Возможности полного клиента (сверка, транспорты,
//! каналы, резервная копия) берутся у [`account::core`] явно; у второго
//! экрана их просто нет, и экран их не показывает.

use std::sync::Arc;

use ratatosk_ffi::companion::FfiCompanionOutgoing;
use ratatosk_ffi::{FfiContact, FfiGroup, FfiMessage, FfiOutgoingFile, RatatoskClient};

use crate::account;
use crate::companion::Companion;

/// Кто открыт сейчас.
pub enum Open {
    Client(Arc<RatatoskClient>),
    Companion(Arc<Companion>),
}

pub fn open() -> Option<Open> {
    account::core()
        .map(|core| Open::Client(Arc::clone(&core.client)))
        .or_else(|| account::companion().map(Open::Companion))
}

/// Открыт ли второй экран, а не полный клиент.
pub fn is_companion() -> bool {
    account::companion().is_some()
}

/// Идентификатор открытого аккаунта в hex — им помечены его настройки.
pub fn id() -> Option<String> {
    account::core().map(|core| core.id.clone()).or_else(|| account::companion().map(|companion| companion.id.clone()))
}

fn closed() -> String {
    "аккаунт не открыт".to_owned()
}

fn told<E: std::fmt::Display>(result: Result<(), E>) -> Result<(), String> {
    result.map_err(|error| error.to_string())
}

// --- Чаты и люди ---------------------------------------------------------------

pub fn contacts() -> Vec<FfiContact> {
    match open() {
        Some(Open::Client(client)) => client.contacts().unwrap_or_default(),
        Some(Open::Companion(companion)) => companion.contacts(),
        None => Vec::new(),
    }
}

pub fn groups() -> Vec<FfiGroup> {
    match open() {
        Some(Open::Client(client)) => client.groups().unwrap_or_default(),
        Some(Open::Companion(companion)) => companion.groups(),
        None => Vec::new(),
    }
}

/// Состав группы у второго экрана приезжает отдельным запросом; у полного
/// клиента он уже лежит в записи о группе.
pub fn want_members(chat_id: &[u8]) {
    if let Some(Open::Companion(companion)) = open() {
        companion.want_members(chat_id);
    }
}

pub fn contact_avatar(peer_ik: &[u8]) -> Option<Vec<u8>> {
    match open()? {
        Open::Client(client) => client.avatar_of(peer_ik.to_vec()).ok().flatten(),
        // У второго экрана место ключа занимает идентификатор чата.
        Open::Companion(companion) => companion.avatar(peer_ik),
    }
}

pub fn group_avatar(chat_id: &[u8]) -> Option<Vec<u8>> {
    match open()? {
        Open::Client(client) => client.group_avatar(chat_id.to_vec()).ok().flatten(),
        Open::Companion(companion) => companion.avatar(chat_id),
    }
}

pub fn my_avatar() -> Option<Vec<u8>> {
    match open()? {
        Open::Client(client) => client.my_avatar().ok().flatten(),
        Open::Companion(companion) => companion.avatar(&[]),
    }
}

pub fn set_my_avatar(bytes: Option<Vec<u8>>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.set_avatar(bytes)),
        Open::Companion(companion) => {
            companion.forget_avatar(&[]);
            told(companion.handle.set_avatar(bytes))
        }
    }
}

pub fn share_contact(to_chat: Vec<u8>, who: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.share_contact(to_chat, who)),
        Open::Companion(companion) => told(companion.handle.share_contact(to_chat, Some(who))),
    }
}

pub fn add_shared_contact(msg_id: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.add_shared_contact(msg_id)),
        Open::Companion(companion) => told(companion.handle.add_shared_contact(msg_id)),
    }
}

pub fn clear_chat(chat_id: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.clear_chat(chat_id)),
        Open::Companion(companion) => told(companion.handle.clear_chat(chat_id)),
    }
}

// --- Группы ----------------------------------------------------------------------

pub fn create_group(title: String) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.create_group(title)),
        Open::Companion(companion) => told(companion.handle.create_group(title)),
    }
}

pub fn rename_group(chat_id: Vec<u8>, title: String) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.rename_group(chat_id, title)),
        Open::Companion(companion) => told(companion.handle.rename_group(chat_id, title)),
    }
}

pub fn invite_to_group(chat_id: Vec<u8>, who: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.invite_to_group(chat_id, who)),
        Open::Companion(companion) => told(companion.handle.invite_to_group(chat_id, who)),
    }
}

pub fn evict_from_group(chat_id: Vec<u8>, who: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.evict_from_group(chat_id, who)),
        Open::Companion(companion) => told(companion.handle.evict_from_group(chat_id, who)),
    }
}

pub fn leave_group(chat_id: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.leave_group(chat_id)),
        Open::Companion(companion) => told(companion.handle.leave_group(chat_id)),
    }
}

pub fn set_group_avatar(chat_id: Vec<u8>, bytes: Option<Vec<u8>>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.set_group_avatar(chat_id, bytes)),
        Open::Companion(companion) => {
            companion.forget_avatar(&chat_id);
            told(companion.handle.set_group_avatar(chat_id, bytes))
        }
    }
}

// --- Переписка -------------------------------------------------------------------

pub fn messages(chat_id: &[u8], limit: u32) -> Vec<FfiMessage> {
    match open() {
        Some(Open::Client(client)) => client.messages(chat_id.to_vec(), limit).unwrap_or_default(),
        Some(Open::Companion(companion)) => companion.messages(chat_id, limit),
        None => Vec::new(),
    }
}

/// Окно сообщений перед названным. У второго экрана листания нет: телефон
/// отвечает целым окном, и подмешивать его к дописанному сверху нечем.
pub fn messages_before(chat_id: &[u8], before: Vec<u8>, limit: u32) -> Vec<FfiMessage> {
    match open() {
        Some(Open::Client(client)) => client.messages_before(chat_id.to_vec(), before, limit).unwrap_or_default(),
        _ => Vec::new(),
    }
}

pub fn message(msg_id: &[u8]) -> Option<FfiMessage> {
    match open()? {
        Open::Client(client) => client.message(msg_id.to_vec()).ok().flatten(),
        Open::Companion(companion) => companion.message(msg_id),
    }
}

/// Последнее сообщение чата: строка для списка и время.
pub fn last_message(chat_id: &[u8]) -> Option<FfiMessage> {
    match open()? {
        Open::Client(client) => client.messages(chat_id.to_vec(), 1).ok()?.pop(),
        // Второй экран знает последнее из списка чатов телефона, а не из
        // переписки: ради строки в списке окно каждого чата не тянем.
        Open::Companion(_) => None,
    }
}

/// То же у второго экрана: готовая строка и время из списка телефона.
pub fn last_line(chat_id: &[u8]) -> Option<(String, u64)> {
    match open()? {
        Open::Companion(companion) => companion.last_of(chat_id),
        Open::Client(_) => None,
    }
}

pub fn send_text(chat_id: Vec<u8>, text: String) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.send_text(chat_id, text)),
        Open::Companion(companion) => told(companion.handle.send_text(chat_id, text)),
    }
}

pub fn reply(chat_id: Vec<u8>, reply_to: Vec<u8>, text: String) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.reply(chat_id, reply_to, text)),
        Open::Companion(companion) => told(companion.handle.send_reply(chat_id, reply_to, text)),
    }
}

pub fn edit_message(chat_id: Vec<u8>, msg_id: Vec<u8>, text: String) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.edit_message(chat_id, msg_id, text)),
        Open::Companion(companion) => told(companion.handle.edit_message(chat_id, msg_id, text)),
    }
}

pub fn delete_messages(chat_id: Vec<u8>, msg_ids: Vec<Vec<u8>>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.delete_messages(chat_id, msg_ids)),
        Open::Companion(companion) => told(companion.handle.delete_messages(chat_id, msg_ids)),
    }
}

pub fn retract_messages(chat_id: Vec<u8>, msg_ids: Vec<Vec<u8>>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.retract_messages(chat_id, msg_ids)),
        Open::Companion(companion) => told(companion.handle.retract_messages(chat_id, msg_ids)),
    }
}

pub fn forward_messages(to_chat: Vec<u8>, msg_ids: Vec<Vec<u8>>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.forward_messages(to_chat, msg_ids)),
        Open::Companion(companion) => told(companion.handle.forward_messages(to_chat, msg_ids)),
    }
}

pub fn set_reaction(chat_id: Vec<u8>, msg_id: Vec<u8>, emoji: Option<String>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.set_reaction(chat_id, msg_id, emoji)),
        // Пустая строка у телефона — «снять реакцию».
        Open::Companion(companion) => told(companion.handle.set_reaction(chat_id, msg_id, emoji.unwrap_or_default())),
    }
}

pub fn mark_read(chat_id: Vec<u8>, up_to: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.mark_read(chat_id, up_to)),
        Open::Companion(companion) => told(companion.handle.mark_read(chat_id, up_to)),
    }
}

// --- Вложения --------------------------------------------------------------------

pub fn accept_file(file_id: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.accept_file(file_id)),
        Open::Companion(companion) => told(companion.handle.accept_file(file_id)),
    }
}

pub fn decline_file(file_id: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.decline_file(file_id)),
        Open::Companion(companion) => told(companion.handle.decline_file(file_id)),
    }
}

pub fn pause_file(file_id: Vec<u8>) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => told(client.pause_file(file_id)),
        Open::Companion(companion) => told(companion.handle.pause_file(file_id)),
    }
}

pub fn preview(file_id: &[u8]) -> Option<Vec<u8>> {
    match open()? {
        Open::Client(client) => client.preview_of(file_id.to_vec()).ok().flatten(),
        Open::Companion(companion) => companion.preview(file_id),
    }
}

/// Отправляет файлы одним сообщением: путь и, если есть, готовое превью.
pub fn send_files(chat_id: Vec<u8>, files: Vec<(String, Option<Vec<u8>>)>, text: String) -> Result<(), String> {
    match open().ok_or_else(closed)? {
        Open::Client(client) => {
            let files = files.into_iter().map(|(path, preview)| FfiOutgoingFile { path, preview }).collect();
            told(client.send_files(chat_id, files, text))
        }
        Open::Companion(companion) => {
            let files = files.into_iter().map(|(path, preview)| FfiCompanionOutgoing { path, preview }).collect();
            told(companion.handle.send_files(chat_id, files, text))
        }
    }
}
