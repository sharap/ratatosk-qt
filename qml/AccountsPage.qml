import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

// Выбор аккаунта: список из реестра, новый, скрытый по PIN, удаление.
EntryPage {
    id: page

    property alias model: rows.model
    signal createRequested()
    signal restoreRequested()

    heading: qsTr("Выберите аккаунт")

    Repeater {
        id: rows

        delegate: ItemDelegate {
            id: row

            required property string accountId
            required property string label

            Layout.fillWidth: true
            enabled: !Session.opening
            onClicked: Session.select(accountId, label)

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
                Label {
                    Layout.fillWidth: true
                    text: row.label
                    font.pixelSize: 16
                    elide: Text.ElideRight
                }
                ToolButton {
                    text: "✕"
                    opacity: 0.6
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Удалить аккаунт")
                    onClicked: {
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
            text: qsTr("Поиск скрытого аккаунта...")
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

    Button {
        Layout.alignment: Qt.AlignHCenter
        flat: true
        enabled: !Session.opening
        text: qsTr("Восстановить из архива")
        onClicked: page.restoreRequested()
    }

    Dialog {
        id: hidden

        parent: Overlay.overlay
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

        parent: Overlay.overlay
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
