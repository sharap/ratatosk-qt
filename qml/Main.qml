import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

ApplicationWindow {
    id: root

    width: Session.shotWidth > 0 ? Session.shotWidth : 960
    height: 640
    visible: true
    title: "Ratatosk"

    Material.theme: Material.System
    Material.accent: Material.Teal

    // Широкое окно показывает список и чат рядом, узкое — что-то одно.
    readonly property bool wide: width >= 720
    property string openTitle: ""
    readonly property bool chatOpen: messages.chatId !== ""

    // Экранная клавиатура идёт за фокусом: есть поле для ввода — показана,
    // фокус ушёл — спрятана.
    function keyboard(visible) {
        Session.keyboard(visible)
    }
    onActiveFocusItemChanged: {
        const item = activeFocusItem
        keyboard((item instanceof TextInput || item instanceof TextEdit) && !item.readOnly)
    }

    ChatListModel { id: chats }
    MessageListModel { id: messages }

    // Проверка без экрана: открыть первый чат, снять окно в файл, выйти.
    Timer {
        interval: 1500
        running: Session.shotPath !== ""
        onTriggered: panes.grabToImage(result => {
            result.saveToFile(Session.shotPath)
            Qt.quit()
        })
    }
    // Замер плавности: прокрутка чата к началу и обратно, время каждого кадра.
    FrameAnimation {
        id: frames

        property var times: []
        onTriggered: times.push(frameTime * 1000)
    }
    SequentialAnimation {
        id: sweep

        PauseAnimation { duration: 2000 }
        ScriptAction { script: { frames.times = []; frames.start() } }
        NumberAnimation {
            target: chatPage.view; property: "contentY"
            to: chatPage.view.originY; duration: 5000
        }
        NumberAnimation {
            target: chatPage.view; property: "contentY"
            to: chatPage.view.originY + chatPage.view.contentHeight - chatPage.view.height
            duration: 5000
        }
        ScriptAction {
            script: {
                frames.stop()
                const t = frames.times.slice(1).sort((a, b) => a - b)
                const sum = t.reduce((a, b) => a + b, 0)
                const at = share => t[Math.min(t.length - 1, Math.floor(t.length * share))].toFixed(1)
                Session.report("прокрутка: кадров " + t.length
                    + ", в среднем " + (sum / t.length).toFixed(1) + " мс (" + (1000 * t.length / sum).toFixed(0) + " к/с)"
                    + ", медиана " + at(0.5) + ", 95% " + at(0.95) + ", худший " + at(1) + " мс"
                    + "; строк " + chatPage.view.count + ", окно " + root.width + "×" + root.height)
                Qt.quit()
            }
        }
    }

    Component.onCompleted: {
        if (Session.bench)
            sweep.start()
        if ((Session.shotPath === "" && !Session.bench) || chats.rowCount(chats.index(-1, -1)) === 0)
            return
        const first = chats.index(0, 0)
        root.openTitle = chats.data(first, Qt.UserRole + 1)
        messages.open(chats.data(first, Qt.UserRole))
        if (Session.shotSay !== "")
            messages.send(Session.shotSay)
    }

    RowLayout {
        id: panes

        anchors.fill: parent
        spacing: 0

        ChatListPage {
            Layout.fillHeight: true
            Layout.fillWidth: !root.wide
            Layout.preferredWidth: 320
            visible: root.wide || !root.chatOpen

            model: chats
            currentChatId: messages.chatId
            onChatPicked: (chatId, title) => {
                root.openTitle = title
                messages.open(chatId)
            }
        }

        Rectangle {
            Layout.fillHeight: true
            Layout.preferredWidth: 1
            visible: root.wide
            color: Material.dividerColor
        }

        ChatPage {
            id: chatPage

            Layout.fillHeight: true
            Layout.fillWidth: true
            visible: root.wide || root.chatOpen

            model: messages
            title: root.openTitle
            showBack: !root.wide
            onBack: messages.open("")
        }
    }
}
