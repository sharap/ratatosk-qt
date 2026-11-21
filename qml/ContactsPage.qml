import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

Page {
    id: page

    property alias model: list.model
    property string currentChatId: ""
    signal contactPicked(string chatId)
    signal addRequested()

    header: ToolBar {
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 16
            anchors.rightMargin: 4

            Label {
                Layout.fillWidth: true
                text: qsTr("Контакты")
                font.pixelSize: 20
                elide: Text.ElideRight
            }
            ToolButton {
                visible: !Session.companion
                text: "+"
                font.pixelSize: 22
                ToolTip.visible: hovered
                ToolTip.text: qsTr("Добавить контакт")
                onClicked: page.addRequested()
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Field {
            id: search
            Layout.fillWidth: true
            Layout.margins: 8
            visible: list.count > 6 || text !== ""
            placeholderText: qsTr("Найти контакт...")
        }
        ListView {
            id: list

            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true

            delegate: ItemDelegate {
                id: row

                required property string chatId
                required property string name
                required property bool verified
                required property bool online
                required property string avatar

                readonly property bool shown: search.text.trim() === ""
                    || name.toLowerCase().indexOf(search.text.trim().toLowerCase()) >= 0

                width: ListView.view.width
                height: shown ? 60 : 0
                visible: shown
                highlighted: chatId === page.currentChatId
                onClicked: page.contactPicked(chatId)

                contentItem: RowLayout {
                    spacing: 12

                    Avatar {
                        size: 40
                        source: row.avatar
                        name: row.name
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Label {
                            Layout.fillWidth: true
                            text: row.name
                            textFormat: Text.PlainText
                            font.pixelSize: 16
                            elide: Text.ElideRight
                        }
                        Label {
                            Layout.fillWidth: true
                            visible: row.online
                            text: qsTr("В сети (LAN)")
                            color: Material.accent
                            font.pixelSize: 12
                        }
                    }
                    Label {
                        visible: row.verified
                        text: "✓"
                        color: Material.accent
                        font.pixelSize: 18
                        ToolTip.visible: verifiedHover.hovered
                        ToolTip.text: qsTr("Профиль подтвержден")
                        HoverHandler { id: verifiedHover }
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
                text: qsTr("Список контактов пуст.")
            }
        }
    }
}
