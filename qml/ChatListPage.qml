import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

Page {
    id: page

    property alias model: list.model
    property string currentChatId: ""
    signal chatPicked(string chatId)
    signal profileRequested()
    signal settingsRequested()
    signal addContactRequested()
    signal createGroupRequested()
    signal createChannelRequested()
    signal subscribeRequested()

    header: ToolBar {
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 16
            anchors.rightMargin: 4

            Label {
                Layout.fillWidth: true
                text: qsTr("Чаты")
                font.pixelSize: 20
                elide: Text.ElideRight
            }
            ToolButton {
                focusPolicy: Qt.NoFocus
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Профиль")
                onClicked: page.profileRequested()

                // Кнопка растягивает своё содержимое, а лицу нужен свой размер.
                contentItem: Item {
                    implicitWidth: 30
                    implicitHeight: 30

                    Avatar {
                        anchors.centerIn: parent
                        width: 30
                        height: 30
                        size: 30
                        backdrop: Qt.darker(Material.primary, 1.35)
                        source: Session.avatar
                        name: Session.displayName
                    }
                }
            }
            ToolButton {
                text: "⋮"
                font.pixelSize: 22
                onClicked: addMenu.open()

                Menu {
                    id: addMenu
                    y: parent.height

                    MenuItem {
                        visible: !Session.companion
                        height: visible ? implicitHeight : 0
                        text: qsTr("Добавить контакт")
                        onTriggered: page.addContactRequested()
                    }
                    MenuItem {
                        text: qsTr("Создать группу")
                        onTriggered: page.createGroupRequested()
                    }
                    MenuItem {
                        visible: !Session.companion
                        height: visible ? implicitHeight : 0
                        text: qsTr("Создать канал")
                        onTriggered: page.createChannelRequested()
                    }
                    MenuItem {
                        visible: !Session.companion
                        height: visible ? implicitHeight : 0
                        text: qsTr("Подписаться на канал")
                        onTriggered: page.subscribeRequested()
                    }
                    MenuSeparator {}
                    MenuItem {
                        text: qsTr("Настройки")
                        onTriggered: page.settingsRequested()
                    }
                }
            }
        }
    }

    // Второй экран без телефона показывает то, что приехало раньше.
    Rectangle {
        id: linkBar

        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        visible: Session.companion && !Session.linked
        height: visible ? linkText.implicitHeight + 16 : 0
        color: Qt.alpha(Material.color(Material.Orange), 0.2)

        Label {
            id: linkText

            // Не anchors.fill: высота полосы считается от текста, и привязка
            // текста к полосе замкнула бы круг.
            x: 8
            y: 8
            width: parent.width - 16
            text: list.count > 0
                ? qsTr("Данные с прошлого подключения — телефон ещё не ответил")
                : qsTr("Подключаемся к телефону…")
            wrapMode: Text.Wrap
            font.pixelSize: 12
        }
    }

    ListView {
        id: list

        anchors.fill: parent
        anchors.topMargin: linkBar.height
        clip: true

        delegate: ItemDelegate {
            id: row

            required property string chatId
            required property string title
            required property string preview
            required property double wallMs
            required property bool group
            required property int unread
            required property string avatar

            width: ListView.view.width
            height: 68
            highlighted: chatId === page.currentChatId
            onClicked: page.chatPicked(chatId)

            contentItem: RowLayout {
                spacing: 12

                Avatar {
                    size: 44
                    source: row.avatar
                    name: row.title
                    group: row.group
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2

                    RowLayout {
                        Layout.fillWidth: true

                        Label {
                            Layout.fillWidth: true
                            text: row.title
                            font.pixelSize: 16
                            elide: Text.ElideRight
                        }
                        Label {
                            text: Qt.formatTime(new Date(row.wallMs), "hh:mm")
                            opacity: 0.6
                            font.pixelSize: 12
                        }
                    }
                    RowLayout {
                        Layout.fillWidth: true

                        Label {
                            Layout.fillWidth: true
                            text: row.preview
                            textFormat: Text.PlainText
                            opacity: 0.7
                            elide: Text.ElideRight
                        }
                        Rectangle {
                            visible: row.unread > 0
                            Layout.preferredWidth: Math.max(20, badge.implicitWidth + 10)
                            Layout.preferredHeight: 20
                            radius: 10
                            color: Material.accent

                            Label {
                                id: badge
                                anchors.centerIn: parent
                                text: row.unread > 99 ? "99+" : row.unread
                                color: "white"
                                font.pixelSize: 11
                            }
                        }
                    }
                }
            }
        }

        Label {
            anchors.centerIn: parent
            width: parent.width - 48
            visible: list.count === 0
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            opacity: 0.7
            text: Session.error !== ""
                ? Session.error
                : Session.companion ? qsTr("Чаты появятся, когда ответит телефон.")
                : qsTr("Чатов пока нет. Добавьте контакт по ссылке — меню «⋮».")
        }
    }

}
