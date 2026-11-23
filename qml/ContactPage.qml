import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Карточка контакта: кто это, сверен ли, и что с ним можно сделать.
DetailPage {
    id: page

    required property ContactCard card
    // Список чатов — выбрать, с кем поделиться.
    property var chats: null
    signal chatRequested(string chatId)
    signal gone()

    function tell(refusal) {
        notice.text = refusal
    }
    function copy(text) {
        clipboard.text = text
        clipboard.selectAll()
        clipboard.copy()
    }

    title: qsTr("Данные контакта")

    TextEdit { id: clipboard; visible: false }

    // Участник группы, с которым личного чата нет.
    Label {
        Layout.fillWidth: true
        visible: !page.card.known
        text: qsTr("Этого человека нет в ваших контактах")
        font.pixelSize: 18
        wrapMode: Text.Wrap
    }
    Label {
        Layout.fillWidth: true
        visible: !page.card.known
        text: qsTr("Он написал в группе. Чтобы завести личный чат, попросите у него ссылку-приглашение и добавьте контакт.")
        wrapMode: Text.Wrap
        opacity: 0.7
    }

    Avatar {
        Layout.alignment: Qt.AlignHCenter
        visible: page.card.known
        size: 128
        source: page.card.avatar
        name: page.card.name
    }
    Label {
        Layout.fillWidth: true
        visible: page.card.known
        horizontalAlignment: Text.AlignHCenter
        text: page.card.name
        textFormat: Text.PlainText
        font.pixelSize: 22
        wrapMode: Text.Wrap
    }
    // Своё имя для контакта не скрывает того, как он назвал себя сам.
    Label {
        Layout.fillWidth: true
        visible: page.card.known && page.card.localName !== ""
        horizontalAlignment: Text.AlignHCenter
        text: qsTr("Никнейм") + ": " + page.card.cardName
        textFormat: Text.PlainText
        opacity: 0.7
        wrapMode: Text.Wrap
    }
    Label {
        Layout.fillWidth: true
        visible: page.card.known
        horizontalAlignment: Text.AlignHCenter
        text: page.card.online ? qsTr("В сети (LAN)") : qsTr("Не в сети")
        color: page.card.online ? Material.accent : Material.foreground
        opacity: page.card.online ? 1 : 0.6
        font.pixelSize: 13
    }

    Label {
        id: notice

        Layout.fillWidth: true
        visible: text !== ""
        wrapMode: Text.Wrap
        color: Material.color(Material.Red)
    }

    RowLayout {
        Layout.fillWidth: true
        visible: page.card.known
        spacing: 8

        Button {
            Layout.fillWidth: true
            highlighted: true
            text: qsTr("Сообщение")
            onClicked: page.chatRequested(page.card.chatId)
        }
        Button {
            Layout.fillWidth: true
            flat: true
            visible: !Session.companion
            text: qsTr("Изменить имя")
            onClicked: rename.open()
        }
    }

    // --- Сверка ---------------------------------------------------------------

    // Ключей и сверки личности на втором экране нет.
    Label {
        Layout.fillWidth: true
        visible: page.card.known && Session.companion
        text: (page.card.verified ? "✓ " + qsTr("Профиль подтвержден") + ". " : "")
            + qsTr("Второй экран показывает только имя и фото: ключей и сверки личности на нём нет. Подтвердить личность можно на телефоне.")
        wrapMode: Text.Wrap
        opacity: 0.7
    }
    Pane {
        Layout.fillWidth: true
        visible: page.card.known && !Session.companion
        Material.elevation: 1

        ColumnLayout {
            anchors.fill: parent
            spacing: 8

            Label {
                Layout.fillWidth: true
                text: page.card.verified ? "✓ " + qsTr("Профиль подтвержден") : qsTr("Не подтвержден")
                color: page.card.verified ? Material.accent : Material.color(Material.Orange)
                font.pixelSize: 16
            }
            Label {
                Layout.fillWidth: true
                visible: !page.card.verified
                text: qsTr("Этот контакт не подтвержден. Проверьте отпечаток для безопасного общения.")
                wrapMode: Text.Wrap
                opacity: 0.8
            }
            Label {
                Layout.fillWidth: true
                text: qsTr("Отпечаток (IK)")
                opacity: 0.6
                font.pixelSize: 12
            }
            Label {
                Layout.fillWidth: true
                text: page.card.fingerprint
                textFormat: Text.PlainText
                font.family: "monospace"
                wrapMode: Text.WrapAnywhere
            }
            RowLayout {
                Layout.fillWidth: true

                Button {
                    flat: true
                    text: qsTr("Копировать")
                    onClicked: page.copy(page.card.fingerprint)
                }
                Item { Layout.fillWidth: true }
                Button {
                    flat: true
                    visible: !page.card.verified
                    text: qsTr("Подтвердить профиль")
                    onClicked: page.tell(page.card.verify(true))
                }
                Button {
                    flat: true
                    visible: page.card.verified
                    text: qsTr("Отозвать доверие")
                    onClicked: revoke.open()
                }
            }
        }
    }

    Button {
        Layout.fillWidth: true
        visible: page.card.known
        flat: true
        text: qsTr("Поделиться контактом")
        onClicked: share.open()
    }
    Button {
        Layout.fillWidth: true
        visible: page.card.known
        flat: true
        text: qsTr("Очистить чат")
        onClicked: clear.open()
    }
    Button {
        Layout.fillWidth: true
        visible: page.card.known && !Session.companion
        flat: true
        text: qsTr("Удалить контакт")
        Material.foreground: Material.Red
        onClicked: removal.open()
    }

    // --- Диалоги ---------------------------------------------------------------

    Dialog {
        id: rename

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Изменить имя контакта")
        onAboutToShow: localName.text = page.card.localName
        onOpened: localName.forceActiveFocus()
        onAccepted: page.tell(page.card.rename(localName.text))

        ColumnLayout {
            anchors.fill: parent

            Field {
                id: localName
                Layout.fillWidth: true
                placeholderText: page.card.cardName
                onAccepted: rename.accept()
            }
        }

        footer: DialogButtonBox {
            Button {
                flat: true
                text: qsTr("Отмена")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
            Button {
                flat: true
                text: qsTr("Сохранить")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    Dialog {
        id: revoke

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Отозвать доверие")
        onAccepted: page.tell(page.card.verify(false))

        ColumnLayout {
            anchors.fill: parent

            // Слова ядра: собеседник об отзыве не узнает.
            Label {
                Layout.fillWidth: true
                text: Session.revocationNotice
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
            }
        }

        footer: DialogButtonBox {
            Button {
                flat: true
                text: qsTr("Отмена")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
            Button {
                flat: true
                text: qsTr("Отозвать доверие")
                Material.foreground: Material.Red
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    Dialog {
        id: clear

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Очистить чат")
        onAccepted: page.tell(page.card.clearChat())

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: qsTr("Это удалит все сообщения в этом чате. Действие нельзя отменить.")
                wrapMode: Text.Wrap
            }
        }

        footer: DialogButtonBox {
            Button {
                flat: true
                text: qsTr("Отмена")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
            Button {
                flat: true
                text: qsTr("Очистить чат")
                Material.foreground: Material.Red
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    Dialog {
        id: removal

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Удалить контакт")
        onAboutToShow: purge.checked = false
        onAccepted: {
            const refusal = page.card.remove(purge.checked)
            page.tell(refusal)
            if (refusal === "")
                page.gone()
        }

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: Session.deletionNotice
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
            }
            CheckBox {
                id: purge
                text: qsTr("Очистить историю чата")
            }
        }

        footer: DialogButtonBox {
            Button {
                flat: true
                text: qsTr("Отмена")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
            Button {
                flat: true
                text: qsTr("Удалить")
                Material.foreground: Material.Red
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    PickChatDialog {
        id: share

        title: qsTr("Поделиться в...")
        model: page.chats
        // Самому человеку его карточку слать незачем.
        hidden: [page.card.chatId]
        onPicked: chatId => page.tell(page.card.share(chatId))
    }
}
