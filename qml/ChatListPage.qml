import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

Page {
    id: page

    property alias model: list.model
    property string currentChatId: ""
    signal chatPicked(string chatId, string title)

    header: ToolBar {
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 16
            anchors.rightMargin: 4

            Label {
                Layout.fillWidth: true
                text: "Чаты"
                font.pixelSize: 20
                elide: Text.ElideRight
            }
            ToolButton {
                text: "Я"
                onClicked: cardDialog.open()
            }
            ToolButton {
                text: "+"
                font.pixelSize: 22
                onClicked: addDialog.open()
            }
        }
    }

    ListView {
        id: list

        anchors.fill: parent
        clip: true

        delegate: ItemDelegate {
            id: row

            required property string chatId
            required property string title
            required property string preview
            required property double wallMs
            required property bool group
            required property int unread

            width: ListView.view.width
            height: 68
            highlighted: chatId === page.currentChatId
            onClicked: page.chatPicked(chatId, title)

            contentItem: RowLayout {
                spacing: 12

                Rectangle {
                    Layout.preferredWidth: 44
                    Layout.preferredHeight: 44
                    radius: row.group ? 12 : 22
                    color: Material.accent

                    Label {
                        anchors.centerIn: parent
                        text: row.title.charAt(0).toUpperCase()
                        color: "white"
                        font.pixelSize: 18
                    }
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
                : "Чатов пока нет. Добавьте контакт по ссылке — кнопка «+»."
        }
    }

    footer: Label {
        padding: 12
        text: "Локальная сеть включена. " + Session.lanNotice
        wrapMode: Text.Wrap
        opacity: 0.6
        font.pixelSize: 11
    }

    Dialog {
        id: addDialog

        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: "Добавить контакт"
        standardButtons: Dialog.Ok | Dialog.Cancel

        onAboutToShow: {
            uri.clear()
            refusal.text = ""
        }
        onAccepted: {
            const reason = Session.addContact(uri.text)
            if (reason !== "") {
                refusal.text = reason
                open()
            }
        }

        ColumnLayout {
            anchors.fill: parent

            TextField {
                id: uri
                Layout.fillWidth: true
                placeholderText: "Ссылка контакта"
                selectByMouse: true
                persistentSelection: true

                TextTools { edit: uri }
            }
            Label {
                id: refusal
                Layout.fillWidth: true
                visible: text !== ""
                wrapMode: Text.Wrap
                color: Material.color(Material.Red)
            }
        }
    }

    Dialog {
        id: cardDialog

        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: "Моя ссылка"
        standardButtons: Dialog.Close

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: "Отпечаток: " + Session.fingerprint
                wrapMode: Text.WrapAnywhere
                opacity: 0.7
            }
            TextArea {
                id: card

                Layout.fillWidth: true
                text: Session.contactUri
                readOnly: true
                selectByMouse: true
                persistentSelection: true

                wrapMode: TextEdit.WrapAnywhere

                TextTools { edit: card }
            }
            Button {
                Layout.alignment: Qt.AlignRight
                flat: true
                text: qsTr("Сменить аккаунт")
                onClicked: {
                    cardDialog.close()
                    Session.logout()
                }
            }
        }
    }
}
