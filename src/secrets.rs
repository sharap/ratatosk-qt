//! Секреты, которым не место в файле настроек: секрет устройства аккаунта
//! и ссылка сопряжения второго экрана.
//!
//! Хранилище — системное, Secret Service (gnome-keyring, KWallet), а говорит
//! с ним `secret-tool` из пакета libsecret: вязать libsecret через небезопасный
//! FFI ради трёх вызовов незачем. Там, где утилиты или службы нет,
//! [`available`] ложно, и вызывающий обязан **не сохранять** секрет вовсе
//! и сказать об этом человеку — а не складывать его в файл.
//!
//! Все вызовы блокирующие (связка ключей может спросить пароль): только
//! не на потоке окна.

use std::io::Write;
use std::process::{Command, Stdio};

/// Ключ секрета устройства: `device-key:<идентификатор аккаунта>`.
pub const DEVICE_KEY_PREFIX: &str = "device-key:";
/// Ключ ссылки сопряжения: `pairing:<идентификатор устройства>`.
pub const PAIRING_PREFIX: &str = "pairing:";

const TOOL: &str = "secret-tool";
/// Признак, по которому наши записи отличаются от чужих в той же связке.
const APPLICATION: [&str; 2] = ["application", "ratatosk-qt"];

fn tool(action: &str, key: &str) -> Command {
    let mut command = Command::new(TOOL);
    command.arg(action);
    if action == "store" {
        command.arg(format!("--label=Ratatosk: {key}"));
    }
    command.args(APPLICATION).args(["key", key]);
    command
}

/// Есть ли чем хранить. Поиск несуществующего ключа: утилита есть, а службы
/// нет — это ошибка в stderr, а не пустой ответ.
pub fn available() -> bool {
    let probe = tool("lookup", "probe").stdin(Stdio::null()).output();
    // Код 1 без жалоб — «такого нет», то есть служба ответила.
    probe.is_ok_and(|output| output.status.success() || output.stderr.is_empty())
}

pub fn get(key: &str) -> Option<Vec<u8>> {
    let output = tool("lookup", key).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    if !output.status.success() {
        return None;
    }
    crate::account::from_hex(String::from_utf8_lossy(&output.stdout).trim()).filter(|value| !value.is_empty())
}

/// Секрет уходит утилите через стандартный ввод, а не доводом: доводы
/// процесса видны всем пользователям машины.
pub fn put(key: &str, value: &[u8]) -> bool {
    let spawned = tool("store", key).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    let Ok(mut child) = spawned else { return false };
    let written = child
        .stdin
        .take()
        .is_some_and(|mut stdin| stdin.write_all(crate::account::to_hex(value).as_bytes()).is_ok());
    let stored = child.wait().is_ok_and(|status| status.success());
    // Записано ли на самом деле, говорит только обратное чтение.
    written && stored && get(key).as_deref() == Some(value)
}

pub fn delete(key: &str) {
    let _ = tool("clear", key).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// Случайные байты от системы — для секрета устройства.
pub fn random(len: usize) -> Option<Vec<u8>> {
    use std::io::Read;

    let mut bytes = vec![0u8; len];
    std::fs::File::open("/dev/urandom").ok()?.read_exact(&mut bytes).ok()?;
    Some(bytes)
}
