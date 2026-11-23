import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Войти как компаньон: этот компьютер становится вторым экраном телефона.
Dialog {
    id: dialog

    readonly property bool portOk: port.text === "" || (/^[0-9]+$/.test(port.text)
        && Number(port.text) >= 1 && Number(port.text) <= 65535)

    parent: T.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(parent.width - 32, 480)
    height: Math.min(parent.height - 32, implicitHeight)
    modal: true
    title: qsTr("Войти как компаньон")

    onAboutToShow: {
        link.clear()
        remember.checked = Session.secretStore
        tor.checked = false
        advanced.checked = false
        port.clear()
        peer.clear()
    }
    onOpened: link.forceActiveFocus()

    Flickable {
        anchors.fill: parent
        implicitHeight: form.implicitHeight
        contentHeight: form.implicitHeight
        clip: true

        ColumnLayout {
            id: form

            width: parent.width
            spacing: 6

            component Note: Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: 0.7
                font.pixelSize: 12
            }

            Note { text: qsTr("Использовать этот компьютер как второй экран для вашего телефона") }
            // Ссылка сопряжения — секрет: показывается точками.
            Field {
                id: link
                Layout.fillWidth: true
                placeholderText: qsTr("Вставить ссылку")
                echoMode: TextInput.Password
                inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
            }
            // Ссылку сопряжения основное устройство показывает кодом.
            ScanButton {
                onScanned: text => link.text = text
            }

            CheckBox {
                id: remember
                Layout.fillWidth: true
                enabled: Session.secretStore
                text: qsTr("Сохранять копию переписки на этом компьютере для работы без телефона")
            }
            // Что это шифрование даёт и чего не даёт — до включения.
            Note {
                Layout.leftMargin: 44
                visible: remember.checked
                text: qsTr("Копия переписки шифруется, но ключ выводится из ссылки сопряжения, которая лежит на этой же машине. Значит защита работает против скопированного файла и резервной копии — и не работает против забранного компьютера.")
            }
            Note {
                visible: !Session.secretStore
                text: qsTr("На этом компьютере нет системного хранилища паролей: сопряжение не будет запомнено, ссылку придётся вставлять при каждом запуске.")
                color: Material.color(Material.Orange)
                opacity: 1
            }

            CheckBox {
                id: tor
                text: qsTr("Подключаться через Tor")
            }
            Note {
                Layout.leftMargin: 44
                text: qsTr("Нужен, если телефон не в одной сети с этим компьютером. Первый подъём идёт десятки секунд, и до него телефон дотянется только по локальной сети.")
            }

            CheckBox {
                id: advanced
                text: qsTr("Дополнительно")
            }
            Field {
                id: port
                Layout.fillWidth: true
                visible: advanced.checked
                placeholderText: qsTr("Порт для входящих (пусто — выберет система)")
                inputMethodHints: Qt.ImhDigitsOnly
            }
            Label {
                visible: advanced.checked && !dialog.portOk
                text: qsTr("Порт — число от 1 до 65535")
                color: Material.color(Material.Red)
                font.pixelSize: 12
            }
            Field {
                id: peer
                Layout.fillWidth: true
                visible: advanced.checked
                placeholderText: qsTr("Адрес телефона, например 192.168.1.5:41234")
                inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
            }
            Note {
                visible: advanced.checked
                text: qsTr("Обычно не нужен: в общей сети телефон находится сам. Пригодится в гостевом Wi-Fi с изоляцией клиентов и за корпоративными точками.")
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
            enabled: link.text.trim() !== "" && dialog.portOk && !Session.opening
            text: qsTr("Добавить")
            onClicked: {
                Session.linkCompanion(link.text, remember.checked && Session.secretStore,
                    advanced.checked && port.text !== "" ? Number(port.text) : 0,
                    advanced.checked ? peer.text : "", tor.checked)
                link.clear()
                dialog.close()
            }
        }
    }
}
