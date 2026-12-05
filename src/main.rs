//! Проба интерфейса Ratatosk на Qt Quick с моделями на Rust.

// На Windows программа без этого открывает рядом чёрное окно консоли.
// Только в выпускной сборке: при отладке вывод в консоль нужен.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod account;
mod app;
mod avatars;
mod backup;
mod cards;
mod channels;
mod companion;
mod data;
mod files;
mod markup;
mod mesh;
mod nearby;
mod models;
mod notify;
mod osk;
mod pairing;
mod pairings;
mod prefs;
mod scan;
mod secrets;
mod seed;
mod session;
// `setMailAccount` принимает ящик целиком, восемью полями: так его зовёт
// QML. Атрибутов на модуле моста cxx-qt не пускает — разрешение здесь.
#[allow(clippy::too_many_arguments)]
mod transports;
mod voice;

use std::time::Instant;

use cxx_qt_lib::{QQmlApplicationEngine, QQuickStyle, QString, QUrl};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let [_, flag, a, b, rest @ ..] = args.as_slice() {
        if flag == "--seed" {
            let bulk = rest.first().and_then(|count| count.parse().ok()).unwrap_or(0);
            return seed::run(a, b, bulk);
        }
    }

    // GNOME и Phosh выставляют сеансу QT_IM_MODULE=ibus. С ней Qt на Wayland
    // не говорит с композитором о вводе текста, и экранная клавиатура не
    // узнаёт о поле. Без неё ввод идёт через композитор — ibus в том числе.
    // До запуска ядра: потом переменные окружения трогать нельзя.
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        std::env::remove_var("QT_IM_MODULE");
    }

    // Журнал ядра — только по просьбе: в файл, названный в переменной.
    // У собранного под Windows приложения потока ошибок нет вовсе, и иначе
    // узнать, отчего не поднялась ступень, неоткуда. Отбор — как RUST_LOG.
    if let Some(path) = std::env::var("RATATOSK_QT_LOG").ok().filter(|path| !path.is_empty()) {
        let filter = std::env::var("RATATOSK_QT_LOG_FILTER").unwrap_or_default();
        ratatosk_ffi::enable_file_logging(filter, path);
    }

    let started = Instant::now();
    // Расшифрованные копии вложений от прошлого запуска — мусор.
    files::clear_media_cache();
    if let Err(error) = account::registry() {
        eprintln!("реестр аккаунтов не открылся: {error}");
    }

    let mut app = app::application_new();
    QQuickStyle::set_style(&QString::from("Material"));

    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/chat/ratatosk/qt/qml/Main.qml"));
    }
    eprintln!("окно загружено за {} мс", started.elapsed().as_millis());

    if let Some(app) = app.as_mut() {
        app::application_exec(app);
    }

    // Движок уходит раньше ядра: его объекты ещё держат подписки.
    drop(engine);
    notify::shutdown();
    account::shutdown();
}
