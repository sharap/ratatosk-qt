import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

// Почтовый ящик: завести новый на chatmail-сервере или задать свой.
Dialog {
    id: dialog

    required property Transports transports
    signal refused(string reason)

    readonly property bool portsOk: port(imapPort.text) && port(smtpPort.text)
    function port(text) {
        const value = Number(text)
        return /^[0-9]+$/.test(text) && value >= 1 && value <= 65535
    }

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(parent.width - 32, 460)
    height: Math.min(parent.height - 32, implicitHeight)
    modal: true
    title: transports.mailConfigured ? qsTr("Изменить ящик") : qsTr("Настроить почту")

    onAboutToShow: {
        tabs.currentIndex = transports.mailConfigured ? 1 : 0
        serverUrl.clear()
        address.text = transports.mailAddress
        password.clear()
        imapHost.text = transports.imapHost
        imapPort.text = transports.imapPort > 0 ? transports.imapPort : "993"
        smtpHost.text = transports.smtpHost
        smtpPort.text = transports.smtpPort > 0 ? transports.smtpPort : "465"
        viaTor.checked = transports.mailViaTor
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        TabBar {
            id: tabs
            Layout.fillWidth: true

            TabButton { text: qsTr("Завести новый ящик") }
            TabButton { text: qsTr("Свой ящик") }
        }

        Flickable {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredHeight: form.implicitHeight
            contentHeight: form.implicitHeight
            clip: true

            ColumnLayout {
                id: form

                width: parent.width
                spacing: 8

                Label {
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === 0
                    text: qsTr("Автоматическая регистрация на chatmail сервере")
                    opacity: 0.7
                    wrapMode: Text.Wrap
                }
                Field {
                    id: serverUrl
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === 0
                    placeholderText: qsTr("URL сервера")
                    inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
                }

                Field {
                    id: address
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === 1
                    placeholderText: qsTr("Email адрес")
                    inputMethodHints: Qt.ImhEmailCharactersOnly | Qt.ImhNoAutoUppercase
                }
                Field {
                    id: password
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === 1
                    // При правке пустой пароль оставляет прежний.
                    placeholderText: dialog.transports.mailConfigured
                        ? qsTr("Пароль (пусто — прежний)") : qsTr("Пароль")
                    echoMode: TextInput.Password
                    inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === 1

                    Field {
                        id: imapHost
                        Layout.fillWidth: true
                        placeholderText: qsTr("IMAP сервер")
                        inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
                    }
                    Field {
                        id: imapPort
                        Layout.preferredWidth: 96
                        placeholderText: qsTr("IMAP порт")
                        inputMethodHints: Qt.ImhDigitsOnly
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === 1

                    Field {
                        id: smtpHost
                        Layout.fillWidth: true
                        placeholderText: qsTr("SMTP сервер")
                        inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
                    }
                    Field {
                        id: smtpPort
                        Layout.preferredWidth: 96
                        placeholderText: qsTr("SMTP порт")
                        inputMethodHints: Qt.ImhDigitsOnly
                    }
                }
                Label {
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === 1 && !dialog.portsOk
                    text: qsTr("Порт — число от 1 до 65535")
                    color: Material.color(Material.Red)
                    font.pixelSize: 12
                }

                CheckBox {
                    id: viaTor
                    text: qsTr("Работать через Tor")
                }
                Label {
                    Layout.fillWidth: true
                    text: qsTr("Скрывает ваш IP от почтового сервера, но работает медленнее")
                    opacity: 0.7
                    font.pixelSize: 12
                    wrapMode: Text.Wrap
                }
            }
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
            enabled: tabs.currentIndex === 0
                ? serverUrl.text.trim() !== ""
                : address.text.trim() !== "" && dialog.portsOk
                    && (password.text !== "" || dialog.transports.mailConfigured)
            text: qsTr("Сохранить")
            onClicked: {
                const reason = tabs.currentIndex === 0
                    ? dialog.transports.createMailAccount(serverUrl.text, viaTor.checked)
                    : dialog.transports.setMailAccount(address.text, password.text, imapHost.text,
                        Number(imapPort.text), smtpHost.text, Number(smtpPort.text), viaTor.checked)
                if (reason !== "")
                    dialog.refused(reason)
                dialog.close()
            }
        }
    }
}
