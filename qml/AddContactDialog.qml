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
    title: qsTr("Добавить контакт")

    onAboutToShow: {
        uri.clear()
        refusal.text = ""
    }
    onOpened: uri.forceActiveFocus()
    onAccepted: {
        // По ссылке, не при встрече: контакт остаётся несверенным.
        const reason = Session.addContact(uri.text)
        if (reason !== "") {
            refusal.text = reason
            open()
        }
    }

    ColumnLayout {
        anchors.fill: parent

        Field {
            id: uri
            Layout.fillWidth: true
            placeholderText: "Ratatosk URI"
            onAccepted: dialog.accept()
        }
        // Карточку показывают кодом в профиле — отсюда её можно снять камерой.
        ScanButton {
            onScanned: text => uri.text = text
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
            enabled: uri.text.trim() !== ""
            text: qsTr("Добавить")
            DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
        }
    }
}
