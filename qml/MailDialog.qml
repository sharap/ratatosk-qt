import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Почтовый ящик: завести новый на chatmail-сервере или задать свой.
Dialog {
    id: dialog

    required property Transports transports
    // Подбор сервера из публичного перечня.
    required property Nearby nearby
    signal refused(string reason)

    readonly property var servers: nearby.serversFound.split("\n").filter(line => line !== "").map(line => line.split("\t"))
    onClosed: nearby.forgetServers()

    readonly property bool portsOk: port(imapPort.text) && port(smtpPort.text)
    function port(text) {
        const value = Number(text)
        return /^[0-9]+$/.test(text) && value >= 1 && value <= 65535
    }

    parent: T.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(parent.width - 32, 460)
    height: Math.min(parent.height - 32, implicitHeight)
    modal: true
    title: transports.mailConfigured ? qsTr("Изменить ящик") : qsTr("Настроить почту")

    onAboutToShow: {
        tabs.currentIndex = transports.mailConfigured ? 1 : 0
        nearby.forgetServers()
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
                    placeholderText: qsTr("Ссылка сервера: https://сервер/new")
                    inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
                }

                // --- Подбор сервера ---------------------------------------------
                // Серверов в сборке нет: перечень приносится по просьбе,
                // а выбирает человек — сервер видит, какие адреса
                // переписываются между собой и когда.
                ColumnLayout {
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === 0
                    spacing: 6

                    Label {
                        Layout.fillWidth: true
                        visible: dialog.nearby.serversState === "idle"
                        text: qsTr("Не знаете, какой сервер назвать? Можно принести публичный перечень и выбрать из него.")
                        opacity: 0.7
                        font.pixelSize: 13
                        wrapMode: Text.Wrap
                    }
                    // Цена вопроса — до него, словами ядра.
                    Label {
                        Layout.fillWidth: true
                        visible: dialog.nearby.serversState === "idle" || dialog.nearby.serversState === "refused"
                        text: dialog.nearby.serverNotice
                        textFormat: Text.PlainText
                        opacity: 0.7
                        font.pixelSize: 12
                        wrapMode: Text.Wrap
                    }
                    Label {
                        Layout.fillWidth: true
                        visible: dialog.nearby.serversState === "refused"
                        text: dialog.nearby.serversRefusal
                        textFormat: Text.PlainText
                        color: Material.color(Material.Orange)
                        font.pixelSize: 13
                        wrapMode: Text.Wrap
                    }
                    Button {
                        flat: true
                        visible: dialog.nearby.serversState === "idle" || dialog.nearby.serversState === "refused"
                        text: dialog.nearby.serversState === "idle" ? qsTr("Принести перечень серверов") : qsTr("Повторить")
                        onClicked: dialog.nearby.lookServers()
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        visible: dialog.nearby.serversState === "looking"
                        spacing: 12

                        BusyIndicator {
                            running: parent.visible
                            implicitWidth: 32
                            implicitHeight: 32
                        }
                        Label {
                            Layout.fillWidth: true
                            text: dialog.transports.torEnabled
                                ? qsTr("Идём за перечнем через Tor — это не быстро…") : qsTr("Идём за перечнем…")
                            wrapMode: Text.Wrap
                        }
                    }
                    Label {
                        Layout.fillWidth: true
                        visible: dialog.nearby.serversState === "found"
                        text: qsTr("Перечень — не наш совет: серверы мы не проверяли, а пояснения к ним — слова его составителей. Перечень неполон. Выберите сервер — ссылка подставится в поле выше; ящик заведётся, только когда нажмёте «Сохранить».")
                        opacity: 0.7
                        font.pixelSize: 12
                        wrapMode: Text.Wrap
                    }
                    Repeater {
                        model: dialog.nearby.serversState === "found" ? dialog.servers : []

                        // Свой ряд, а не RadioButton с подменённым содержимым:
                        // без собственной подписи кружок у него встаёт
                        // посередине и ложится поверх текста.
                        delegate: RowLayout {
                            id: choice

                            required property var modelData

                            Layout.fillWidth: true
                            spacing: 4

                            RadioButton {
                                Layout.alignment: Qt.AlignTop
                                padding: 4
                                checked: serverUrl.text === choice.modelData[1]
                                onClicked: serverUrl.text = choice.modelData[1]
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                Layout.topMargin: 8
                                Layout.bottomMargin: 6
                                spacing: 0

                                Label {
                                    Layout.fillWidth: true
                                    text: choice.modelData[0]
                                    textFormat: Text.PlainText
                                    font.pixelSize: 14
                                    elide: Text.ElideMiddle
                                }
                                // Чужой текст — простым текстом.
                                Label {
                                    Layout.fillWidth: true
                                    visible: text !== ""
                                    text: choice.modelData[2] || ""
                                    textFormat: Text.PlainText
                                    opacity: 0.7
                                    font.pixelSize: 12
                                    wrapMode: Text.Wrap
                                }
                                // Выбрать можно и касанием подписи.
                                TapHandler {
                                    onTapped: serverUrl.text = choice.modelData[1]
                                }
                            }
                        }
                    }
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
