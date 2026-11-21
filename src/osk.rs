//! Экранная клавиатура Phosh (squeekboard или stevia).
//!
//! По протоколу text-input Qt включает поле один раз — когда окно получает
//! фокус, — и больше композитору ничего не говорит: спрятанная клавиатура
//! не возвращается, а при уходе из поля не прячется. Поэтому зовём её
//! напрямую, методом `sm.puri.OSK0.SetVisible` — им же пользуется кнопка
//! клавиатуры в самом Phosh. Вызов идёт через `gdbus` (пакет glib), чтобы
//! не тянуть D-Bus-библиотеку ради одного метода.

use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Sender};
use std::sync::OnceLock;

/// Очередь к одному потоку: вызовы должны дойти в том порядке, в каком
/// были сделаны, а окно ждать `gdbus` не должно.
static QUEUE: OnceLock<Option<Sender<bool>>> = OnceLock::new();

pub fn set_visible(visible: bool) {
    let queue = QUEUE.get_or_init(|| {
        let phosh = std::env::var("XDG_CURRENT_DESKTOP")
            .is_ok_and(|desktop| desktop.split(':').any(|name| name == "Phosh"));
        if !phosh {
            return None;
        }
        let (sender, calls) = channel::<bool>();
        std::thread::Builder::new()
            .name("osk".into())
            .spawn(move || {
                for visible in calls {
                    let done = Command::new("gdbus")
                        .args(["call", "--session", "--dest", "sm.puri.OSK0"])
                        .args(["--object-path", "/sm/puri/OSK0"])
                        .args(["--method", "sm.puri.OSK0.SetVisible"])
                        .arg(visible.to_string())
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .status();
                    if let Err(error) = done {
                        // Без gdbus дальше пробовать незачем.
                        eprintln!("экранная клавиатура: gdbus не запустился: {error}");
                        return;
                    }
                }
            })
            .ok()?;
        Some(sender)
    });
    if let Some(queue) = queue {
        let _ = queue.send(visible);
    }
}
