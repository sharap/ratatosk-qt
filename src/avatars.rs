//! Лица контактов, групп и своё — в виде, который понимает `Image` в QML.
//!
//! Картинка отдаётся окну адресом `data:`: байты остаются в памяти и на диск
//! открытым текстом не ложатся — лицо контакта выдавало бы, с кем человек
//! переписывается. Строка собирается один раз и живёт до смены аватарки
//! или выхода из аккаунта.

use std::collections::HashMap;
use std::sync::Mutex;

use ratatosk_ffi::FfiEvent;

use crate::data;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Whose {
    Me,
    Contact(Vec<u8>),
    Group(Vec<u8>),
}

static CACHE: Mutex<Option<HashMap<Whose, String>>> = Mutex::new(None);

fn cached(whose: Whose, load: impl FnOnce() -> Option<Vec<u8>>) -> String {
    let mut guard = CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let cache = guard.get_or_insert_with(HashMap::new);
    if let Some(url) = cache.get(&whose) {
        return url.clone();
    }
    // Запрос идёт без замка: у второго экрана он уходит телефону, а ответ
    // приходит событием, которое само чистит эту память.
    drop(guard);
    let loaded = load();
    // У второго экрана «нет» значит «ещё не приехало»: запоминать нельзя,
    // иначе приехавшее лицо так и не покажется.
    if loaded.is_none() && data::is_companion() {
        return String::new();
    }
    let url = loaded.map(|bytes| data_url(&bytes)).unwrap_or_default();
    CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get_or_insert_with(HashMap::new)
        .insert(whose, url.clone());
    url
}

pub fn mine() -> String {
    cached(Whose::Me, data::my_avatar)
}

pub fn of_contact(peer_ik: &[u8]) -> String {
    cached(Whose::Contact(peer_ik.to_vec()), || data::contact_avatar(peer_ik))
}

pub fn of_group(chat_id: &[u8]) -> String {
    cached(Whose::Group(chat_id.to_vec()), || data::group_avatar(chat_id))
}

/// Событие ядра: устаревшее выбрасывается, следующий показ перечитает.
pub fn on_event(event: &FfiEvent) {
    let stale = match event {
        FfiEvent::OwnAvatarChanged => Whose::Me,
        FfiEvent::AvatarChanged { peer_ik } => Whose::Contact(peer_ik.clone()),
        // Отзыв сверки прячет лицо, удаление контакта — тоже.
        FfiEvent::ContactChanged { peer_ik } | FfiEvent::ContactRemoved { peer_ik } => {
            Whose::Contact(peer_ik.clone())
        }
        FfiEvent::GroupAvatarChanged { chat_id } => Whose::Group(chat_id.clone()),
        _ => return,
    };
    forget(stale);
}

fn forget(whose: Whose) {
    if let Some(cache) = CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_mut() {
        cache.remove(&whose);
    }
}

/// Своё лицо сменили отсюда: события ядра можно не ждать.
pub fn forget_mine() {
    forget(Whose::Me);
}

pub fn forget_group(chat_id: &[u8]) {
    forget(Whose::Group(chat_id.to_vec()));
}

/// Выход из аккаунта: лица одного аккаунта другому не показываются.
pub fn clear() {
    *CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
}

/// Тип картинки по первым байтам. Незнакомое не показываем вовсе: гадать,
/// каким декодером открыть чужие байты, незачем.
fn mime(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

pub fn data_url(bytes: &[u8]) -> String {
    match mime(bytes) {
        Some(mime) => format!("data:{mime};base64,{}", base64(bytes)),
        None => String::new(),
    }
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = u32::from(chunk[0]) << 16
            | u32::from(*chunk.get(1).unwrap_or(&0)) << 8
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for at in 0..4 {
            if at <= chunk.len() {
                out.push(ALPHABET[(word >> (18 - 6 * at) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Картинка, которую окно подготовило и положило во временный файл.
/// Файл после чтения стирается: это копия, и нужна она один раз.
pub fn take_picked(path: &str) -> Result<Vec<u8>, String> {
    take_file(path, ratatosk_ffi::max_avatar_bytes() as usize)
}

/// То же с произвольным пределом размера — для превью вложений.
pub fn take_file(path: &str, limit: usize) -> Result<Vec<u8>, String> {
    let path = path.trim();
    let path = path.strip_prefix("file://").unwrap_or(path);
    let bytes = std::fs::read(path).map_err(|e| format!("картинка не прочиталась: {e}"));
    let _ = std::fs::remove_file(path);
    let bytes = bytes?;
    if bytes.len() > limit {
        return Err(format!("картинка больше допустимого: {} из {} КБ", bytes.len() / 1024, limit / 1024));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[0xFF, 0xFE, 0xFD, 0xFC]), "//79/A==");
    }

    #[test]
    fn unknown_bytes_are_not_shown() {
        assert_eq!(data_url(b"<svg onload=alert(1)>"), "");
        assert!(data_url(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0]).starts_with("data:image/jpeg;base64,"));
    }
}
