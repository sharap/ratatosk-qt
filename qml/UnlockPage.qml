import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

// Открытие выбранного аккаунта. Поле PIN появляется, только когда тихая
// попытка открыть без него не удалась.
EntryPage {
    id: page

    function submit() {
        if (!Session.opening)
            Session.unlock(pin.text)
    }

    heading: qsTr("С возвращением")
    caption: Session.selectedLabel

    onVisibleChanged: pin.clear()

    Field {
        id: pin
        Layout.fillWidth: true
        visible: Session.pinRequired
        enabled: !Session.opening
        placeholderText: "PIN"
        echoMode: TextInput.Password
        inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
        onAccepted: page.submit()
        onVisibleChanged: if (visible) forceActiveFocus()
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
        spacing: 12

        BusyIndicator { Layout.preferredWidth: 32; Layout.preferredHeight: 32 }
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Label {
                Layout.fillWidth: true
                text: qsTr("Открываем аккаунт…")
                wrapMode: Text.Wrap
            }
            Label {
                Layout.fillWidth: true
                visible: Session.pinRequired
                text: qsTr("Ключ выводится из PIN — это занимает несколько секунд.")
                wrapMode: Text.Wrap
                opacity: 0.7
                font.pixelSize: 12
            }
        }
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: 12

        Button {
            Layout.fillWidth: true
            flat: true
            text: qsTr("Назад")
            onClicked: Session.deselect()
        }
        Button {
            Layout.fillWidth: true
            visible: Session.pinRequired
            highlighted: true
            enabled: !Session.opening && pin.text !== ""
            text: qsTr("Разблокировать")
            onClicked: page.submit()
        }
    }
}
