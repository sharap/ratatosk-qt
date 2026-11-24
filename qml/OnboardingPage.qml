import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Создание аккаунта. Показан, когда аккаунтов ещё нет или человек
// попросил завести новый.
EntryPage {
    id: page

    property bool canCancel: false
    signal cancelled()
    signal restoreRequested()
    signal companionRequested()

    readonly property bool filled: label.text.trim() !== "" && name.text.trim() !== ""

    function submit() {
        if (!filled || Session.opening)
            return
        if (pin.text === "")
            noPin.open()
        else
            Session.create(label.text, name.text, pin.text, bind.checked)
    }

    heading: "Ratatosk"
    caption: qsTr("Переписка без серверов и без учётных записей")

    Field {
        id: label
        Layout.fillWidth: true
        placeholderText: qsTr("Ярлык аккаунта")
        onAccepted: name.forceActiveFocus()
    }
    Label {
        Layout.fillWidth: true
        Layout.topMargin: -8
        Layout.leftMargin: 4
        text: qsTr("Виден только на этом компьютере")
        opacity: 0.6
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }
    Field {
        id: name
        Layout.fillWidth: true
        placeholderText: qsTr("Отображаемое имя")
        onAccepted: pin.forceActiveFocus()
    }
    Field {
        id: pin
        Layout.fillWidth: true
        placeholderText: qsTr("Введите PIN (необязательно)")
        echoMode: TextInput.Password
        inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
        onAccepted: page.submit()
    }

    // Привязка к машине выбирается один раз, при создании, и только там,
    // где есть системное хранилище секретов.
    CheckBox {
        id: bind
        visible: Session.secretStore
        text: qsTr("Привязать к этому компьютеру")
    }
    Label {
        Layout.fillWidth: true
        Layout.leftMargin: 44
        Layout.topMargin: -8
        visible: Session.secretStore
        text: bind.checked
            ? qsTr("Секрет хранится в системной связке ключей. Переустановка системы или сброс связки ключей — потеря переписки: её не вернёт ни PIN, ни резервная фраза. Выбирается один раз, при создании.")
            : qsTr("Файл аккаунта не откроется на другой машине — ни с PIN, ни без него.")
        color: bind.checked ? Material.color(Material.Orange) : Material.foreground
        opacity: bind.checked ? 1 : 0.7
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }

    Label {
        Layout.fillWidth: true
        visible: text !== ""
        text: Session.error
        wrapMode: Text.Wrap
        color: Material.color(Material.Red)
    }
    RowLayout {
        Layout.fillWidth: true
        visible: Session.opening

        BusyIndicator { Layout.preferredWidth: 32; Layout.preferredHeight: 32 }
        Label {
            Layout.fillWidth: true
            text: qsTr("Открываем аккаунт…")
            wrapMode: Text.Wrap
        }
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: 12

        Button {
            Layout.fillWidth: true
            visible: page.canCancel
            flat: true
            text: qsTr("Отмена")
            onClicked: page.cancelled()
        }
        Button {
            Layout.fillWidth: true
            highlighted: true
            enabled: page.filled && !Session.opening
            text: qsTr("Создать профиль")
            onClicked: page.submit()
        }
    }

    Flow {
        Layout.alignment: Qt.AlignHCenter
        spacing: 8

        Button {
            flat: true
            enabled: !Session.opening
            text: qsTr("Войти как компаньон")
            onClicked: page.companionRequested()
        }
        Button {
            flat: true
            enabled: !Session.opening
            text: qsTr("Восстановить из архива")
            onClicked: page.restoreRequested()
        }
    }

    FirewallNote {
        Layout.fillWidth: true
        Layout.topMargin: 8
        ahead: true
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

    Dialog {
        id: noPin

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Без PIN")

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: Session.noPinWarning
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
            }
        }

        footer: DialogButtonBox {
            Button {
                flat: true
                text: qsTr("Создать без PIN")
                Material.foreground: Material.Red
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
            Button {
                highlighted: true
                text: qsTr("Отмена")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
        }
        onAccepted: Session.create(label.text, name.text, "", bind.checked)
    }
}
