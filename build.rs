use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(
        QmlModule::new("chat.ratatosk.qt")
            .qml_files(["qml/Main.qml", "qml/ChatListPage.qml", "qml/ChatPage.qml", "qml/TextTools.qml"]),
    )
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .files(["src/models.rs", "src/session.rs"])
    .build();
}
