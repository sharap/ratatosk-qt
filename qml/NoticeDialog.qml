import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import QtQuick.Templates as T

// Слова ядра перед действием: прочитать и подтвердить или отказаться.
Dialog {
    id: dialog

    // Тексты по одному на абзац; пустые пропускаются.
    property var texts: []
    property string acceptText: qsTr("Продолжить")
    // Что сделать по согласию — задаётся перед показом.
    property var then: null

    function ask(texts, then) {
        dialog.texts = texts.filter(text => text !== "")
        dialog.then = then
        // Говорить нечего — и спрашивать не о чем.
        if (dialog.texts.length === 0)
            then()
        else
            open()
    }

    parent: T.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(parent.width - 32, 440)
    modal: true
    onAccepted: if (then) then()

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Repeater {
            model: dialog.texts

            delegate: Label {
                required property string modelData

                Layout.fillWidth: true
                text: modelData
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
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
            text: dialog.acceptText
            DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
        }
    }
}
