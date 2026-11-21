use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(
        QmlModule::new("chat.ratatosk.qt")
            .qml_files(["qml/Main.qml", "qml/ChatListPage.qml", "qml/ChatPage.qml", "qml/TextTools.qml",
                "qml/Field.qml",
                "qml/EntryPage.qml",
                "qml/OnboardingPage.qml",
                "qml/UnlockPage.qml",
                "qml/AccountsPage.qml",
            ]),
    )
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .files(["src/models.rs", "src/session.rs"])
    .build();
}
