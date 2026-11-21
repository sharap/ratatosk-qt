import QtQuick
import Qt.labs.platform as Platform

// Значок в области уведомлений. В отдельном файле и грузится через Loader:
// модуля может не быть, а там, где нет самой области (Phosh), значок
// просто не появляется — `available` тогда ложно.
Item {
    id: tray

    property bool windowVisible: true
    property int unread: 0
    readonly property bool available: icon.available
    signal toggleRequested()
    signal quitRequested()

    Platform.SystemTrayIcon {
        id: icon

        visible: available
        icon.source: "qrc:/qt/qml/chat/ratatosk/qt/assets/icon.png"
        tooltip: tray.unread > 0 ? qsTr("Ratatosk — непрочитанных: %1").arg(tray.unread) : "Ratatosk"
        // Щелчок по значку показывает или прячет окно.
        onActivated: reason => {
            if (reason !== Platform.SystemTrayIcon.Context)
                tray.toggleRequested()
        }

        menu: Platform.Menu {
            Platform.MenuItem {
                text: tray.windowVisible ? qsTr("Скрыть") : qsTr("Открыть")
                onTriggered: tray.toggleRequested()
            }
            Platform.MenuSeparator {}
            Platform.MenuItem {
                text: qsTr("Выход")
                onTriggered: tray.quitRequested()
            }
        }
    }
}
