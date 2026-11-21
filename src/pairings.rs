//! Сопряжения второго экрана: что о них помнит этот компьютер и как по ним
//! подключаются.
//!
//! Ссылка сопряжения — секрет: она и есть ключ к телефону. Её место —
//! системное хранилище секретов, а в файле настроек лежит только то, что
//! нужно показать в списке: имя телефона и два выбора человека. Без
//! хранилища сопряжение не запоминается вовсе, и снимок переписки не
//! пишется — без ссылки открыть его в следующий раз было бы нечем.

use std::path::PathBuf;
use std::sync::Arc;

use ratatosk_ffi::companion::RatatoskCompanion;
use sha2::{Digest, Sha256};

use crate::companion::Companion;
use crate::{account, prefs, secrets};

pub struct Pairing {
    pub phone_name: String,
    pub use_cache: bool,
    pub use_tor: bool,
}

pub struct Connected {
    pub companion: Arc<Companion>,
    pub phone_name: String,
    /// Пишется ли снимок переписки.
    pub cached: bool,
}

fn key(device_id: &str) -> String {
    format!("pairing.{device_id}")
}

pub fn get(device_id: &str) -> Option<Pairing> {
    let value = prefs::get(&key(device_id))?;
    let mut fields = value.split('\t');
    Some(Pairing {
        phone_name: fields.next()?.to_owned(),
        use_cache: fields.next() == Some("1"),
        use_tor: fields.next() == Some("1"),
    })
}

fn save(device_id: &str, pairing: &Pairing) {
    // Табуляция в имени телефона сломала бы разбор.
    let name = pairing.phone_name.replace(['\t', '\n'], " ");
    let value = format!("{name}\t{}\t{}", u8::from(pairing.use_cache), u8::from(pairing.use_tor));
    prefs::set(&key(device_id), Some(&value));
    let mut ids = ids();
    if !ids.iter().any(|known| known == device_id) {
        ids.push(device_id.to_owned());
        prefs::set("pairings", Some(&ids.join(",")));
    }
}

/// Идентификаторы запомненных сопряжений, в порядке появления.
pub fn ids() -> Vec<String> {
    prefs::get("pairings")
        .map(|list| list.split(',').filter(|id| !id.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default()
}

fn base_dir() -> Result<PathBuf, String> {
    let dir = account::root().join("companions");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    }
    Ok(dir)
}

fn cache_path(device_id: &str) -> Result<String, String> {
    Ok(base_dir()?.join(format!("{device_id}.db")).to_string_lossy().into_owned())
}

/// Каталог состояния onion — свой у каждой ссылки и постоянный: адрес
/// выводится из секрета сопряжения, а arti держит там состояние сети;
/// одноразовый каталог означал бы полный подъём на каждый запуск.
/// Имя — короткая метка ссылки, а не сама ссылка.
fn tor_dir(uri: &str) -> Result<String, String> {
    let digest = Sha256::digest(uri.as_bytes());
    let dir = base_dir()?.join(format!("tor-{}", &account::to_hex(&digest)[..16]));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.to_string_lossy().into_owned())
}

fn secret_key(device_id: &str) -> String {
    format!("{}{device_id}", secrets::PAIRING_PREFIX)
}

/// Подключается к телефону. **Долго и блокирует**: связка ключей может
/// спросить пароль, а поднятие потоков ядра не мгновенно — звать не
/// с потока окна.
///
/// `known` — идентификатор сохранённого сопряжения: ссылка тогда берётся
/// из хранилища секретов, а `uri` не читается.
pub fn connect(
    uri: String,
    known: Option<String>,
    remember: bool,
    port: u16,
    peer: Option<String>,
    tor: bool,
) -> Result<Connected, String> {
    let fail = |reason: String| format!("Не удалось подключиться к телефону: {reason}");
    let uri = match &known {
        Some(device_id) => secrets::get(&secret_key(device_id))
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .ok_or("Ссылки сопряжения нет в системном хранилище паролей — вставьте её заново")?,
        None => uri,
    };
    // Снимок сопряжения, которое уже знаем, — в его собственном файле.
    let initial_cache = match &known {
        Some(device_id) if remember => Some(cache_path(device_id).map_err(fail)?),
        _ => None,
    };
    let tor_dir = if tor { Some(tor_dir(&uri).map_err(fail)?) } else { None };
    let handle = RatatoskCompanion::open(uri.clone(), port, peer, initial_cache.clone(), tor_dir)
        .map_err(|e| fail(e.to_string()))?;
    let companion = Companion::open(handle);
    let phone_name = companion.handle.phone_name();

    // Запомнить сопряжение можно только вместе со ссылкой, а ссылке место
    // в хранилище ОС. Без него не запоминаем вовсе — и снимок не пишем.
    let mut cached = initial_cache.is_some();
    if remember && known.is_none() && secrets::available() && secrets::put(&secret_key(&companion.id), uri.as_bytes())
    {
        if let Ok(path) = cache_path(&companion.id) {
            cached = companion.handle.set_cache_path(Some(path)).is_ok();
        }
        save(&companion.id, &Pairing { phone_name: phone_name.clone(), use_cache: cached, use_tor: tor });
    } else if let Some(device_id) = &known {
        // Имя телефона могло смениться с прошлого раза.
        save(device_id, &Pairing { phone_name: phone_name.clone(), use_cache: cached, use_tor: tor });
    }
    Ok(Connected { companion, phone_name, cached })
}

/// Включает или выключает снимок переписки открытого второго экрана.
pub fn set_cache(companion: &Companion, enabled: bool) -> Result<(), String> {
    let failed = |_| "Не удалось переключить копию переписки".to_owned();
    let known = get(&companion.id);
    if !enabled {
        // Стирает файл само ядро: путь `None` — «не класть никуда».
        companion.handle.set_cache_path(None).map_err(failed)?;
        if let Some(mut pairing) = known {
            pairing.use_cache = false;
            save(&companion.id, &pairing);
        }
        return Ok(());
    }
    // Снимок без ссылки — файл, который нечем открыть.
    if secrets::get(&secret_key(&companion.id)).is_none() {
        return Err(
            "Ссылки сопряжения нет в хранилище паролей — копию переписки нечем будет открыть в следующий раз"
                .to_owned(),
        );
    }
    companion.handle.set_cache_path(Some(cache_path(&companion.id)?)).map_err(failed)?;
    let mut pairing = known.unwrap_or(Pairing {
        phone_name: companion.handle.phone_name(),
        use_cache: true,
        use_tor: false,
    });
    pairing.use_cache = true;
    save(&companion.id, &pairing);
    Ok(())
}

/// Забывает сопряжение: запись, ссылку в хранилище и снимок переписки.
pub fn forget(device_id: &str) {
    prefs::set(&key(device_id), None);
    let ids: Vec<String> = ids().into_iter().filter(|known| known != device_id).collect();
    prefs::set("pairings", if ids.is_empty() { None } else { Some(ids.join(",")) }.as_deref());
    secrets::delete(&secret_key(device_id));
    // Снимок без ссылки — мёртвый груз на диске.
    if let Ok(path) = cache_path(device_id) {
        let _ = std::fs::remove_file(path);
    }
    for setting in ["notify_name", "notify_text"] {
        prefs::set(&format!("{setting}.{device_id}"), None);
    }
}
