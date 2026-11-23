import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Профиль: как меня видят другие и чем со мной связаться.
DetailPage {
    id: page

    function tell(refusal) {
        notice.color = Material.color(Material.Red)
        notice.text = refusal
    }
    function copy(text, said) {
        clipboard.text = text
        clipboard.selectAll()
        clipboard.copy()
        notice.color = Material.accent
        notice.text = said
    }

    title: qsTr("Профиль")

    TextEdit { id: clipboard; visible: false }

    Avatar {
        Layout.alignment: Qt.AlignHCenter
        size: 128
        source: Session.avatar
        name: Session.displayName
    }
    RowLayout {
        Layout.alignment: Qt.AlignHCenter

        Button {
            flat: true
            text: qsTr("Сменить картинку")
            onClicked: picker.open()
        }
        Button {
            flat: true
            visible: Session.avatar !== ""
            text: qsTr("Удалить фото")
            onClicked: page.tell(Session.setAvatarFile(""))
        }
    }

    Label {
        id: notice

        Layout.fillWidth: true
        visible: text !== ""
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
    }

    Label {
        Layout.fillWidth: true
        visible: Session.companion
        text: qsTr("Это второй экран телефона: ключи, отпечаток и ссылка-приглашение живут на телефоне. Фото профиля можно посмотреть и сменить здесь — оно уйдёт на телефон. Имя задаётся на телефоне.")
        wrapMode: Text.Wrap
        opacity: 0.7
    }
    Label {
        text: qsTr("Отображаемое имя")
        opacity: 0.6
        font.pixelSize: 12
    }
    RowLayout {
        Layout.fillWidth: true

        Label {
            Layout.fillWidth: true
            text: Session.displayName
            textFormat: Text.PlainText
            font.pixelSize: 18
            wrapMode: Text.Wrap
        }
        Button {
            flat: true
            visible: !Session.companion
            text: qsTr("Изменить")
            onClicked: rename.open()
        }
    }
    Label {
        id: restartNote

        Layout.fillWidth: true
        visible: false
        text: qsTr("Примечание: смена имени станет видна другим после перезапуска приложения.")
        wrapMode: Text.Wrap
        opacity: 0.7
        font.pixelSize: 12
    }

    Label {
        Layout.topMargin: 8
        visible: !Session.companion
        text: qsTr("Отпечаток (IK)")
        opacity: 0.6
        font.pixelSize: 12
    }
    Label {
        Layout.fillWidth: true
        visible: !Session.companion
        text: Session.fingerprint
        textFormat: Text.PlainText
        font.family: "monospace"
        wrapMode: Text.WrapAnywhere
    }
    // Flow, а не строка: три кнопки на узком экране в ряд не помещаются.
    Flow {
        Layout.fillWidth: true
        visible: !Session.companion
        spacing: 8

        Button {
            flat: true
            text: qsTr("Копировать")
            onClicked: page.copy(Session.fingerprint, "")
        }
        Button {
            flat: true
            text: qsTr("Мой QR-код")
            onClicked: qrDialog.open()
        }
        // Ссылку — в буфер только по явной просьбе: в ней мои адреса.
        Button {
            highlighted: true
            text: qsTr("Копировать ссылку")
            onClicked: Session.contactUri !== ""
                ? page.copy(Session.contactUri, qsTr("Ссылка скопирована"))
                : page.tell(qsTr("Не удалось получить ссылку"))
        }
    }

    Label {
        Layout.fillWidth: true
        Layout.topMargin: 16
        text: qsTr("Важные уведомления безопасности")
        font.bold: true
        wrapMode: Text.Wrap
    }
    Label {
        Layout.fillWidth: true
        text: Session.notices
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        opacity: 0.7
        font.pixelSize: 12
    }

    Button {
        Layout.fillWidth: true
        Layout.topMargin: 8
        flat: true
        text: qsTr("Сменить аккаунт")
        onClicked: Session.logout()
    }

    // Код показывается по просьбе, как и ссылка: в нём мои адреса.
    Dialog {
        id: qrDialog

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        title: qsTr("Мой QR-код")
        standardButtons: Dialog.Close

        ColumnLayout {
            spacing: 12

            QrCode {
                id: qr

                readonly property int side: Math.min(360, qrDialog.parent.width - 80, qrDialog.parent.height - 220)

                Layout.preferredWidth: side
                Layout.preferredHeight: side
                Layout.alignment: Qt.AlignHCenter
                // Строится, только пока окно открыто.
                text: qrDialog.visible ? Session.contactUri : ""
            }
            Label {
                Layout.preferredWidth: qr.side
                visible: qrDialog.visible && !qr.fits
                text: qsTr("Ссылка не поместилась в QR-код — скопируйте её текстом.")
                wrapMode: Text.Wrap
                color: Material.color(Material.Red)
            }
            Label {
                Layout.preferredWidth: qr.side
                horizontalAlignment: Text.AlignHCenter
                text: Session.displayName + "\n" + Session.fingerprint
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
                opacity: 0.7
                font.pixelSize: 12
            }
        }
    }

    AvatarPicker {
        id: picker

        apply: path => Session.setAvatarFile(path)
        onRefused: reason => page.tell(reason)
    }

    Dialog {
        id: rename

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Отображаемое имя")
        onAboutToShow: newName.text = Session.displayName
        onOpened: newName.forceActiveFocus()
        onAccepted: {
            if (newName.text.trim() !== Session.displayName) {
                Session.setName(newName.text)
                restartNote.visible = true
            }
        }

        ColumnLayout {
            anchors.fill: parent

            Field {
                id: newName
                Layout.fillWidth: true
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
                enabled: newName.text.trim() !== ""
                text: qsTr("Сохранить")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }
}
