//! Объект приложения Qt — `QApplication`, а не `QGuiApplication`: значку
//! в трее на рабочих столах без своей области уведомлений для Qt нужен
//! модуль виджетов. Создаёт его `cpp/application.h` — единственный C++
//! в репозитории.

#[cxx::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("ratatosk-qt/cpp/application.h");

        type QApplication;

        #[rust_name = "application_new"]
        fn ratatoskApplicationNew() -> UniquePtr<QApplication>;

        #[rust_name = "application_exec"]
        fn ratatoskApplicationExec(app: Pin<&mut QApplication>) -> i32;
    }
}

pub use ffi::{application_exec, application_new};
