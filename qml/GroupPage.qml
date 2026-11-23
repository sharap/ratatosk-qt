import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// О группе: название, картинка, состав и всё, что меняет состав.
DetailPage {
    id: page

    required property GroupCard card
    // Контакты — выбрать, кого пригласить.
    property var contacts: null
    signal chatRequested(string chatId)

    readonly property var memberRows: card.members === "" ? [] : card.members.split("\n").map(line => {
        const parts = line.split("\t")
        return { ik: parts[0], name: parts[1], me: parts[2] === "1" }
    })
    // Исключать вправе создатель, который в группе: выходом это не снимается,
    // но и не действует, пока он снаружи.
    readonly property bool canManage: card.mine && card.joined

    function tell(refusal) {
        notice.text = refusal
    }

    title: qsTr("О группе")

    Label {
        Layout.fillWidth: true
        visible: !page.card.known
        text: qsTr("Группа не найдена")
        font.pixelSize: 18
    }

    Avatar {
        Layout.alignment: Qt.AlignHCenter
        visible: page.card.known
        size: 128
        group: true
        source: page.card.avatar
        name: page.card.title
    }
    RowLayout {
        Layout.alignment: Qt.AlignHCenter
        visible: page.canManage

        Button {
            flat: true
            text: qsTr("Сменить картинку")
            onClicked: picker.open()
        }
        Button {
            flat: true
            visible: page.card.avatar !== ""
            text: qsTr("Удалить фото")
            onClicked: page.tell(page.card.setAvatarFile(""))
        }
    }
    Label {
        Layout.fillWidth: true
        visible: page.card.known
        horizontalAlignment: Text.AlignHCenter
        text: page.card.title
        textFormat: Text.PlainText
        font.pixelSize: 22
        wrapMode: Text.Wrap
    }
    Label {
        Layout.fillWidth: true
        visible: page.card.known && page.card.createdMs > 0
        horizontalAlignment: Text.AlignHCenter
        text: qsTr("Создана: %1").arg(new Date(page.card.createdMs).toLocaleDateString(Qt.locale(), "d MMMM yyyy"))
        opacity: 0.6
        font.pixelSize: 13
    }
    Label {
        Layout.fillWidth: true
        visible: page.card.known && !page.card.joined
        text: qsTr("Вы вышли из группы. Переписка осталась только для чтения.")
        wrapMode: Text.Wrap
        color: Material.color(Material.Orange)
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
            text: qsTr("Открыть чат")
            onClicked: page.chatRequested(page.card.chatId)
        }
        Button {
            Layout.fillWidth: true
            flat: true
            visible: page.canManage
            text: qsTr("Переименовать")
            onClicked: rename.open()
        }
    }

    // --- Состав ----------------------------------------------------------------

    RowLayout {
        Layout.fillWidth: true
        Layout.topMargin: 8
        visible: page.card.known

        Label {
            Layout.fillWidth: true
            text: qsTr("Участников: %1").arg(page.memberRows.length)
            font.bold: true
        }
        // Позвать вправе любой участник.
        Button {
            flat: true
            visible: page.card.joined
            text: qsTr("Пригласить")
            onClicked: invite.open()
        }
    }
    Repeater {
        model: page.memberRows

        delegate: RowLayout {
            id: member

            required property var modelData

            Layout.fillWidth: true
            spacing: 12

            Avatar {
                size: 36
                name: member.modelData.name
            }
            Label {
                Layout.fillWidth: true
                text: member.modelData.name + (member.modelData.me ? " (" + qsTr("Вы") + ")" : "")
                textFormat: Text.PlainText
                elide: Text.ElideRight
            }
            Button {
                flat: true
                visible: page.canManage && !member.modelData.me
                text: qsTr("Исключить")
                Material.foreground: Material.Red
                onClicked: {
                    evict.ik = member.modelData.ik
                    evict.name = member.modelData.name
                    evict.open()
                }
            }
        }
    }

    Button {
        Layout.fillWidth: true
        Layout.topMargin: 8
        visible: page.card.known
        flat: true
        text: qsTr("Очистить чат")
        onClicked: clear.open()
    }
    Button {
        Layout.fillWidth: true
        visible: page.card.known && page.card.joined
        flat: true
        text: qsTr("Покинуть группу")
        Material.foreground: Material.Red
        onClicked: leave.open()
    }

    // --- Диалоги ---------------------------------------------------------------

    AvatarPicker {
        id: picker

        title: qsTr("Картинка группы")
        apply: path => page.card.setAvatarFile(path)
        onRefused: reason => page.tell(reason)
    }

    Dialog {
        id: rename

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Переименовать")
        onAboutToShow: newTitle.text = page.card.title
        onOpened: newTitle.forceActiveFocus()
        onAccepted: page.tell(page.card.rename(newTitle.text))

        ColumnLayout {
            anchors.fill: parent

            Field {
                id: newTitle
                Layout.fillWidth: true
                placeholderText: qsTr("Название группы")
                maximumLength: Session.maxGroupTitle
                onAccepted: if (text.trim() !== "") rename.accept()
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
                enabled: newTitle.text.trim() !== ""
                text: qsTr("Сохранить")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    PickChatDialog {
        id: invite

        title: qsTr("Пригласить в группу")
        // Слова ядра: вступление раскрывает участникам адреса друг друга.
        notice: Session.groupJoinNotice
        emptyText: qsTr("Все ваши контакты уже в группе.")
        model: page.contacts
        answerRole: "peerIk"
        hidden: page.memberRows.map(member => member.ik)
        onPicked: peerIk => page.tell(page.card.invite(peerIk))
    }

    Dialog {
        id: evict

        property string ik: ""
        property string name: ""

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Исключить %1?").arg(name)
        onAccepted: page.tell(page.card.evict(ik))

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: Session.evictionNotice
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
                text: qsTr("Исключить")
                Material.foreground: Material.Red
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    Dialog {
        id: leave

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Покинуть группу")
        onAccepted: page.tell(page.card.leave())

        ColumnLayout {
            anchors.fill: parent
            spacing: 12

            Label {
                Layout.fillWidth: true
                text: Session.leaveNotice
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
            }
            // Только создателю: предупреждение, которое видят все,
            // перестают читать.
            Label {
                Layout.fillWidth: true
                visible: page.card.mine
                text: Session.ownerLeaveNotice
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                color: Material.color(Material.Orange)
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
                text: qsTr("Покинуть группу")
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
}
