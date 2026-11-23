import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

Dialog {
    id: dialog

    parent: T.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(parent.width - 32, 420)
    modal: true
    title: qsTr("Создать группу")

    onAboutToShow: {
        title.clear()
        refusal.text = ""
    }
    onOpened: title.forceActiveFocus()
    onAccepted: {
        const reason = Session.createGroup(title.text)
        if (reason !== "") {
            refusal.text = reason
            open()
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Field {
            id: title
            Layout.fillWidth: true
            placeholderText: qsTr("Название группы")
            // Поле останавливает человека до нажатия, а не после отказа.
            maximumLength: Session.maxGroupTitle
            onAccepted: if (text.trim() !== "") dialog.accept()
        }
        // Слова ядра — до создания: сказанное после уже не предупреждение.
        Label {
            Layout.fillWidth: true
            text: Session.groupJoinNotice
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            opacity: 0.7
            font.pixelSize: 12
        }
        Label {
            id: refusal
            Layout.fillWidth: true
            visible: text !== ""
            wrapMode: Text.Wrap
            color: Material.color(Material.Red)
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
            enabled: title.text.trim() !== ""
            text: qsTr("Создать группу")
            DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
        }
    }
}
