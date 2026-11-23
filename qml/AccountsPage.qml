import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Выбор аккаунта: список из реестра, новый, скрытый по PIN, удаление.
EntryPage {
    id: page

    property alias model: rows.model
    signal createRequested()
    signal restoreRequested()
    signal companionRequested()

    heading: qsTr("Выберите аккаунт")

    Repeater {
        id: rows

        delegate: ItemDelegate {
            id: row

            required property string accountId
            required property string label
            // Запомненное сопряжение второго экрана, а не свой аккаунт.
            required property bool companion

            Layout.fillWidth: true
            enabled: !Session.opening
            onClicked: companion ? Session.openPairing(accountId) : Session.select(accountId, label)

            contentItem: RowLayout {
                spacing: 12

                Rectangle {
                    Layout.preferredWidth: 40
                    Layout.preferredHeight: 40
                    radius: 20
                    color: Material.accent

                    Label {
                        anchors.centerIn: parent
                        text: row.label.charAt(0).toUpperCase()
                        color: "white"
                        font.pixelSize: 17
                    }
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    Label {
                        Layout.fillWidth: true
                        text: row.label
                        textFormat: Text.PlainText
                        font.pixelSize: 16
                        elide: Text.ElideRight
                    }
                    Label {
                        visible: row.companion
                        text: qsTr("Второй экран")
                        opacity: 0.6
                        font.pixelSize: 12
                    }
                }
                ToolButton {
                    text: "✕"
                    opacity: 0.6
                    ToolTip.visible: hovered
                    ToolTip.text: row.companion ? qsTr("Удалить сопряжение") : qsTr("Удалить аккаунт")
                    onClicked: {
                        if (row.companion) {
                            unpair.deviceId = row.accountId
                            unpair.label = row.label
                            return unpair.open()
                        }
                        removal.accountId = row.accountId
                        removal.label = row.label
                        removal.refusal = ""
                        removal.open()
                    }
                }
            }
        }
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
            text: qsTr("Подождите…")
            wrapMode: Text.Wrap
        }
    }
    RowLayout {
        Layout.fillWidth: true
        Layout.topMargin: 8
        spacing: 12

        Button {
            Layout.fillWidth: true
            flat: true
            enabled: !Session.opening
            text: qsTr("Найти скрытый")
            onClicked: hidden.open()
        }
        Button {
            Layout.fillWidth: true
            highlighted: true
            enabled: !Session.opening
            text: qsTr("Новый аккаунт")
            onClicked: page.createRequested()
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

    Dialog {
        id: unpair

        property string deviceId: ""
        property string label: ""

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Удалить сопряжение")
        onAccepted: Session.removePairing(deviceId)

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: qsTr("Этот компьютер забудет телефон «%1»: ссылку сопряжения и сохранённую копию переписки. На самом телефоне сопряжение останется — отозвать его можно там.").arg(unpair.label)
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

    Dialog {
        id: hidden

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Найти скрытый")
        onAboutToShow: hiddenPin.clear()
        onOpened: hiddenPin.forceActiveFocus()
        onAccepted: if (hiddenPin.text !== "") Session.findHidden(hiddenPin.text)

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: qsTr("Введите PIN для поиска скрытого аккаунта")
                wrapMode: Text.Wrap
            }
            Field {
                id: hiddenPin
                Layout.fillWidth: true
                placeholderText: "PIN"
                echoMode: TextInput.Password
                inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
                onAccepted: hidden.accept()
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
                text: qsTr("Найти")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    Dialog {
        id: removal

        property string accountId: ""
        property string label: ""
        property string refusal: ""

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Удалить аккаунт «%1»?").arg(label)

        ColumnLayout {
            anchors.fill: parent
            spacing: 12

            Label {
                Layout.fillWidth: true
                text: qsTr("Будут стёрты переписка, вложения и ключи этого аккаунта на этом компьютере. Вернуть их не сможет ни PIN, ни резервная фраза — только резервная копия, если вы её делали.")
                wrapMode: Text.Wrap
            }
            Label {
                Layout.fillWidth: true
                text: qsTr("Обещать, что байты исчезли с диска, нельзя: на флеш-памяти запись поверх не гарантирована. Делается всё, что возможно из приложения.")
                wrapMode: Text.Wrap
                opacity: 0.7
                font.pixelSize: 12
            }
            Label {
                Layout.fillWidth: true
                visible: text !== ""
                text: removal.refusal
                wrapMode: Text.Wrap
                color: Material.color(Material.Red)
            }
        }

        footer: DialogButtonBox {
            Button {
                flat: true
                text: qsTr("Удалить")
                Material.foreground: Material.Red
                onClicked: {
                    removal.refusal = Session.wipe(removal.accountId)
                    if (removal.refusal === "")
                        removal.close()
                }
            }
            Button {
                highlighted: true
                text: qsTr("Отмена")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
        }
    }
}
