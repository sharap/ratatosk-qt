import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

// Настройки: ступени доставки, сообщения, уведомления, тема, аккаунт.
DetailPage {
    id: page

    required property Transports transports
    // Цвета темы на выбор: имя для настройки и сам цвет.
    required property var themeColors

    function tell(refusal) {
        notice.text = refusal
    }
    function flag(key, fallback) {
        // Счётчик читается явно: по нему привязка узнаёт о новой записи.
        return Session.prefsRev >= 0 && Session.pref(key, fallback ? "1" : "0") === "1"
    }
    function megabytes(bytes) {
        return (bytes / 1048576).toFixed(bytes < 10485760 ? 1 : 0) + " " + qsTr("МБ")
    }
    readonly property string mailStateText: {
        switch (transports.mailState) {
        case "none": return qsTr("Не настроено")
        case "connecting": return qsTr("Подключаемся")
        case "ready": return qsTr("В сети")
        case "failed": return qsTr("Не удалось подключиться")
        default: return qsTr("Не в сети")
        }
    }

    title: qsTr("Настройки")
    onVisibleChanged: if (visible) transports.refresh()

    Connections {
        target: page.transports
        function onFailed(reason) {
            page.tell(reason)
        }
    }

    component Section: Label {
        Layout.fillWidth: true
        Layout.topMargin: 12
        font.bold: true
        color: Material.accent
    }
    // Строка настройки: название, пояснение и то, чем её переключают.
    component Row: RowLayout {
        id: row

        property string name: ""
        property string hint: ""
        property color hintColor: Material.foreground
        default property alias control: slot.data

        Layout.fillWidth: true
        spacing: 12

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Label {
                Layout.fillWidth: true
                text: row.name
                font.pixelSize: 16
                wrapMode: Text.Wrap
            }
            Label {
                Layout.fillWidth: true
                visible: text !== ""
                text: row.hint
                textFormat: Text.PlainText
                color: row.hintColor
                opacity: row.hintColor === Material.foreground ? 0.7 : 1
                font.pixelSize: 12
                wrapMode: Text.Wrap
            }
        }
        Item {
            id: slot
            Layout.preferredWidth: childrenRect.width
            Layout.preferredHeight: childrenRect.height
        }
    }

    Label {
        id: notice

        Layout.fillWidth: true
        visible: text !== ""
        wrapMode: Text.Wrap
        color: Material.color(Material.Red)
    }

    // --- Транспорты -------------------------------------------------------------

    Section { text: qsTr("Транспорты") }

    Row {
        name: qsTr("LAN транспорт")
        hint: qsTr("Подключаться к контактам в локальной сети")

        Switch {
            checked: page.transports.lanEnabled
            // Включение — только после слов ядра о том, что оно раскрывает.
            onToggled: {
                if (checked) {
                    checked = false
                    lanWarning.open()
                } else {
                    page.tell(page.transports.setEnabled("lan", false))
                }
            }
        }
    }
    Row {
        name: qsTr("Tor транспорт")
        hint: page.transports.torBlocked !== ""
            ? qsTr("Заблокировано: %1").arg(page.transports.torBlocked)
            : page.transports.torEnabled && page.transports.torFraction >= 0 && page.transports.torFraction < 1
                ? qsTr("Подключение: %1%").arg(Math.round(page.transports.torFraction * 100))
                : page.transports.torEnabled && page.transports.onion !== ""
                    ? page.transports.onion
                    : qsTr("Использовать Tor для анонимного общения")
        hintColor: page.transports.torBlocked !== "" ? Material.color(Material.Red) : Material.foreground

        Switch {
            checked: page.transports.torEnabled
            onToggled: page.tell(page.transports.setEnabled("onion", checked))
        }
    }
    Row {
        name: qsTr("Почтовый транспорт")
        hint: qsTr("Использовать электронную почту (chatmail) как резервный канал")

        Switch {
            checked: page.transports.mailEnabled
            enabled: page.transports.mailConfigured
            onToggled: page.tell(page.transports.setEnabled("mail", checked))
        }
    }
    ColumnLayout {
        Layout.fillWidth: true
        Layout.leftMargin: 12
        spacing: 2

        Label {
            Layout.fillWidth: true
            text: page.mailStateText
                + (page.transports.mailAddress !== "" ? " · " + page.transports.mailAddress : "")
                + (page.transports.mailDetail !== "" ? " · " + page.transports.mailDetail : "")
            textFormat: Text.PlainText
            color: page.transports.mailState === "failed" ? Material.color(Material.Red) : Material.foreground
            opacity: page.transports.mailState === "failed" ? 1 : 0.7
            font.pixelSize: 12
            wrapMode: Text.Wrap
        }
        Label {
            Layout.fillWidth: true
            visible: page.transports.mailboxLimit > 0
            text: qsTr("Ящик занят: %1 из %2").arg(page.megabytes(page.transports.mailboxUsed)).arg(page.megabytes(page.transports.mailboxLimit))
            opacity: 0.7
            font.pixelSize: 12
        }
        Label {
            Layout.fillWidth: true
            visible: page.transports.mailboxCrowded
            text: qsTr("Ящик почти полон — письма могут перестать приходить")
            color: Material.color(Material.Orange)
            font.pixelSize: 12
            wrapMode: Text.Wrap
        }
        RowLayout {
            Button {
                flat: true
                text: page.transports.mailConfigured ? qsTr("Изменить ящик") : qsTr("Настроить почту")
                onClicked: mail.open()
            }
            Button {
                flat: true
                visible: page.transports.mailConfigured
                text: qsTr("Удалить почтовый аккаунт")
                Material.foreground: Material.Red
                onClicked: mailRemoval.open()
            }
        }
    }
    Row {
        visible: page.transports.btHasRadio
        name: qsTr("Bluetooth транспорт")
        hint: qsTr("Доставка рядом без сети")

        Switch {
            checked: page.transports.btEnabled
            onToggled: page.tell(page.transports.setEnabled("bt", checked))
        }
    }

    // --- Сообщения ----------------------------------------------------------------

    Section { text: qsTr("Сообщения") }

    Row {
        name: qsTr("Отправлять по Ctrl+Enter")
        hint: qsTr("Enter будет переносить строку. Выключено — Enter отправляет, Shift+Enter переносит.")

        Switch {
            checked: page.flag("send_ctrl_enter", false)
            onToggled: Session.setPref("send_ctrl_enter", checked ? "1" : "0")
        }
    }

    // --- Уведомления ----------------------------------------------------------------

    Section { text: qsTr("Конфиденциальность уведомлений") }

    Label {
        Layout.fillWidth: true
        text: qsTr("Управляйте информацией, отображаемой в системных уведомлениях.")
        opacity: 0.7
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }
    Row {
        name: qsTr("Показывать имя отправителя")

        Switch {
            checked: page.flag("notify_name." + Session.selectedId, true)
            onToggled: Session.setPref("notify_name." + Session.selectedId, checked ? "1" : "0")
        }
    }
    Row {
        name: qsTr("Показывать текст сообщения")

        Switch {
            checked: page.flag("notify_text." + Session.selectedId, true)
            onToggled: Session.setPref("notify_text." + Session.selectedId, checked ? "1" : "0")
        }
    }

    // --- Тема ------------------------------------------------------------------------

    Section { text: qsTr("Тема чата") }

    Label {
        text: qsTr("Цвет темы")
        font.pixelSize: 16
    }
    Flow {
        Layout.fillWidth: true
        spacing: 8

        Repeater {
            model: page.themeColors

            delegate: Rectangle {
                id: swatch

                required property var modelData
                readonly property bool chosen: Session.prefsRev >= 0
                    && Session.pref("theme_color", "") === modelData.name

                width: 40
                height: 40
                radius: 20
                color: modelData.color
                border.width: chosen ? 3 : 0
                border.color: Material.foreground

                Label {
                    anchors.centerIn: parent
                    visible: swatch.modelData.name === ""
                    text: qsTr("Авто")
                    color: "white"
                    font.pixelSize: 10
                }
                TapHandler {
                    onTapped: Session.setPref("theme_color", swatch.modelData.name)
                }
            }
        }
    }

    // --- Аккаунт -----------------------------------------------------------------------

    Section { text: qsTr("Аккаунт") }

    Button {
        Layout.fillWidth: true
        flat: true
        text: qsTr("Сменить аккаунт")
        onClicked: Session.logout()
    }
    Button {
        Layout.fillWidth: true
        flat: true
        text: qsTr("Выход")
        onClicked: Qt.quit()
    }

    // --- Диалоги -------------------------------------------------------------------------

    Dialog {
        id: lanWarning

        parent: Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Видимость в LAN")
        onAccepted: page.tell(page.transports.setEnabled("lan", true))

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: Session.lanNotice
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
                text: qsTr("Включить")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    Dialog {
        id: mailRemoval

        parent: Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Удалить почтовый аккаунт")
        onAccepted: page.tell(page.transports.clearMailAccount())

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: qsTr("Вы уверены, что хотите удалить настройки почты?")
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
                text: qsTr("Удалить")
                Material.foreground: Material.Red
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    MailDialog {
        id: mail

        transports: page.transports
        onRefused: reason => page.tell(reason)
    }
}
