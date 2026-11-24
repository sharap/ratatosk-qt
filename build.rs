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
                "qml/Avatar.qml",
                "qml/AddContactDialog.qml",
                "qml/CreateGroupDialog.qml",
                "qml/PickChatDialog.qml",
                "qml/AvatarPicker.qml",
                "qml/DetailPage.qml",
                "qml/ContactsPage.qml",
                "qml/ContactPage.qml",
                "qml/GroupPage.qml",
                "qml/ProfilePage.qml",
                "qml/SettingsPage.qml",
                "qml/MailDialog.qml",
                "qml/NoticeDialog.qml",
                "qml/LinesDialog.qml",
                "qml/QrCode.qml",
                "qml/Attachment.qml",
                "qml/Tinted.qml",
                "qml/FirewallNote.qml",
                "qml/MediaViewer.qml",
                "qml/Player.qml",
                "qml/VideoViewer.qml",
                "qml/Tray.qml",
                "qml/BackupFlow.qml",
                "qml/ChannelDialogs.qml",
                "qml/ChannelPage.qml",
                "qml/CompanionDialog.qml",
                "qml/PairedDevices.qml",
                "qml/DialogButtons.qml",
                "qml/StateSwitch.qml",
                "qml/NearbyDialog.qml",
                "qml/QrScanner.qml",
                "qml/ScanButton.qml",
                "qml/QrScannerProbe.qml",
                "qml/QrFilePicker.qml",
                "qml/VideoRecorder.qml",
            ]),
    )
    .qt_module("Quick")
    .qt_module("QuickControls2")
    // Виджеты — ради QApplication: без него нет значка в трее там, где
    // рабочий стол не даёт Qt своей области уведомлений.
    .qt_module("Widgets")
    .files(["src/models.rs", "src/session.rs", "src/cards.rs", "src/transports.rs", "src/mesh.rs", "src/files.rs", "src/voice.rs", "src/notify.rs", "src/app.rs", "src/backup.rs", "src/channels.rs", "src/pairing.rs", "src/nearby.rs", "src/scan.rs"])
    .qrc_resources(["assets/icon.png"])
    .build();

    // Виджеты нужны только прокладке cpp/application.h, а она лежит
    // в статической библиотеке, которая на строке компоновщика стоит после
    // библиотек Qt. С `--as-needed` он к тому моменту уже решил, что
    // виджеты никому не нужны, и выбросил их (так выходит на postmarketOS).
    // Названная ещё раз в конце строки, библиотека подхватывается.
    println!("cargo::rustc-link-arg=-lQt6Widgets");
}
