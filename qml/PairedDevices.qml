import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Сопряжённые устройства: вторые экраны этого аккаунта. Раздел настроек
// полного клиента — у второго экрана своих сопряжений нет.
ColumnLayout {
    id: section

    required property Pairing pairing
    signal refused(string reason)

    readonly property var rows: pairing.devices === "" ? []
        : pairing.devices.split("\n").map(line => line.split("\t"))

    function day(ms) {
        return new Date(ms).toLocaleDateString(Qt.locale(), "d MMMM yyyy")
    }
    // Ссылка — секрет: уходя из окна, убираем её и из буфера обмена,
    // если она там ещё лежит.
    function forgetCopied(uri) {
        if (uri === "")
            return
        probe.clear()
        probe.paste()
        if (probe.text === uri) {
            probe.text = " "
            probe.selectAll()
            probe.copy()
        }
        probe.clear()
    }

    spacing: 8

    TextEdit { id: probe; visible: false }

    Label {
        Layout.fillWidth: true
        text: qsTr("Второй экран для этого аккаунта: у него нет своих ключей и истории, для собеседников вы остаётесь одним пользователем.")
        opacity: 0.7
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }
    Label {
        visible: section.rows.length === 0
        text: qsTr("Сопряжённых устройств нет")
        opacity: 0.7
    }
    Repeater {
        model: section.rows

        delegate: RowLayout {
            required property var modelData

            Layout.fillWidth: true
            spacing: 12

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                Label {
                    Layout.fillWidth: true
                    text: modelData[1]
                    textFormat: Text.PlainText
                    font.pixelSize: 16
                    elide: Text.ElideRight
                }
                Label {
                    Layout.fillWidth: true
                    text: (modelData[4] === "1" ? qsTr("На связи")
                        : Number(modelData[3]) > 0 ? qsTr("Последний раз на связи %1").arg(section.day(Number(modelData[3])))
                        : qsTr("Ни разу не подключалось"))
                        + " · " + qsTr("Сопряжено %1").arg(section.day(Number(modelData[2])))
                    color: modelData[4] === "1" ? Material.accent : Material.foreground
                    opacity: modelData[4] === "1" ? 1 : 0.7
                    font.pixelSize: 12
                    wrapMode: Text.Wrap
                }
                Label {
                    Layout.fillWidth: true
                    text: modelData[6] === "1" ? qsTr("Доступно и вне общей сети")
                        : qsTr("Работает, когда устройства в одной сети")
                    opacity: 0.7
                    font.pixelSize: 12
                    wrapMode: Text.Wrap
                }
                Label {
                    Layout.fillWidth: true
                    visible: modelData[5] === "1"
                    text: qsTr("Больше 30 суток без связи — кэш на устройстве стёрт")
                    color: Material.color(Material.Orange)
                    font.pixelSize: 12
                    wrapMode: Text.Wrap
                }
            }
            Button {
                flat: true
                text: qsTr("Отозвать")
                Material.foreground: Material.Red
                onClicked: {
                    revoke.deviceId = modelData[0]
                    revoke.label = modelData[1]
                    revoke.open()
                }
            }
        }
    }
    Button {
        flat: true
        text: qsTr("Сопрячь устройство")
        onClicked: naming.open()
    }

    // --- Название нового устройства ---------------------------------------------

    Dialog {
        id: naming

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Сопрячь устройство")
        onAboutToShow: label.text = qsTr("Ноутбук")
        onOpened: label.forceActiveFocus()
        onAccepted: {
            const reason = section.pairing.start(label.text)
            if (reason !== "")
                section.refused(reason)
        }

        ColumnLayout {
            anchors.fill: parent

            Field {
                id: label
                Layout.fillWidth: true
                placeholderText: qsTr("Название устройства")
                onAccepted: if (text.trim() !== "") naming.accept()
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
                enabled: label.text.trim() !== ""
                text: qsTr("Продолжить")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    // --- Ссылка сопряжения: показывается один раз -------------------------------

    Dialog {
        id: linking

        // Что было в окне — чтобы убрать ссылку из буфера при закрытии.
        property string shown: ""

        function leave(revoke) {
            section.forgetCopied(shown)
            shown = ""
            copied.visible = false
            section.pairing.finish(revoke)
        }

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 480)
        height: Math.min(parent.height - 32, implicitHeight)
        modal: true
        // Окно закрывают кнопками: случайный щелчок мимо унёс бы ссылку,
        // которую больше не показать.
        closePolicy: Popup.NoAutoClose
        visible: section.pairing.pending
        title: section.pairing.pendingConnected
            ? qsTr("Устройство «%1» подключено").arg(section.pairing.pendingLabel)
            : qsTr("Сопрячь устройство")

        Flickable {
            anchors.fill: parent
            implicitHeight: linkForm.implicitHeight
            contentHeight: linkForm.implicitHeight
            clip: true

            ColumnLayout {
                id: linkForm

                width: parent.width
                spacing: 10

                RowLayout {
                    Layout.fillWidth: true
                    visible: section.pairing.pendingUri === "" && !section.pairing.pendingConnected
                    spacing: 12

                    BusyIndicator { Layout.preferredWidth: 32; Layout.preferredHeight: 32 }
                    Label { text: qsTr("Готовим ссылку…") }
                }
                Label {
                    Layout.fillWidth: true
                    visible: section.pairing.pendingUri !== "" && !section.pairing.pendingConnected
                    text: qsTr("Отсканируйте код на втором устройстве или вставьте ссылку в «Войти как компаньон».")
                    wrapMode: Text.Wrap
                }
                QrCode {
                    readonly property int side: Math.min(300, linking.parent.width - 96)

                    Layout.preferredWidth: side
                    Layout.preferredHeight: side
                    Layout.alignment: Qt.AlignHCenter
                    visible: section.pairing.pendingUri !== "" && !section.pairing.pendingConnected && fits
                    text: linking.visible ? section.pairing.pendingUri : ""
                }
                Label {
                    Layout.fillWidth: true
                    visible: section.pairing.pendingUri !== "" && !section.pairing.pendingConnected
                    text: qsTr("Ссылка показывается один раз: в ней секрет сопряжения, и больше она нигде не хранится. Кто её получит — станет вторым экраном этого аккаунта до отзыва.")
                    wrapMode: Text.Wrap
                    color: Material.color(Material.Orange)
                    font.pixelSize: 12
                }
                Label {
                    id: copied
                    visible: false
                    text: qsTr("Скопировано — при закрытии окна ссылка уйдёт из буфера")
                    color: Material.accent
                    font.pixelSize: 12
                }
            }
        }

        footer: DialogButtons {
            Button {
                flat: true
                visible: section.pairing.pendingUri !== "" && !section.pairing.pendingConnected
                text: qsTr("Копировать ссылку")
                onClicked: {
                    linking.shown = section.pairing.pendingUri
                    probe.text = linking.shown
                    probe.selectAll()
                    probe.copy()
                    probe.clear()
                    copied.visible = true
                }
            }
            Button {
                flat: true
                text: section.pairing.pendingConnected ? qsTr("Готово") : qsTr("Закрыть")
                onClicked: section.pairing.pendingConnected ? linking.leave(false) : closing.open()
            }
        }
    }

    // Закрыть окно до подключения — решить судьбу сопряжения.
    Dialog {
        id: closing

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 440)
        modal: true
        title: qsTr("Устройство ещё не подключилось")

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: qsTr("После закрытия ссылка больше не покажется. Если вы её никуда не передали, сопряжение лучше отменить — иначе в списке останется запись, по которой никто не подключится.")
                wrapMode: Text.Wrap
            }
        }

        footer: DialogButtons {
            Button {
                flat: true
                text: qsTr("Закрыть, ссылка передана")
                onClicked: {
                    closing.close()
                    linking.leave(false)
                }
            }
            Button {
                flat: true
                text: qsTr("Отменить сопряжение")
                Material.foreground: Material.Red
                onClicked: {
                    closing.close()
                    linking.leave(true)
                }
            }
        }
    }

    Dialog {
        id: revoke

        property string deviceId: ""
        property string label: ""

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Отозвать «%1»?").arg(label)
        onAccepted: {
            const reason = section.pairing.revoke(deviceId)
            if (reason !== "")
                section.refused(reason)
        }

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: qsTr("Сессия оборвётся сразу: устройство перестанет видеть переписку и писать от вашего имени. Подключить его снова можно только новым сопряжением.")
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
                text: qsTr("Отозвать")
                Material.foreground: Material.Red
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }
}
