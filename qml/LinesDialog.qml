import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import QtQuick.Templates as T

// Список строк: пиры меша, реле nostr. `apply` получает текст и отвечает
// пустой строкой или тем, что в нём не подошло, — тогда окно не закрывается.
Dialog {
    id: dialog

    property string hint: ""
    property string lines: ""
    property var apply: null

    parent: T.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(parent.width - 32, 480)
    modal: true

    onAboutToShow: {
        editor.text = lines
        refusal.text = ""
    }
    onOpened: editor.forceActiveFocus()

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        Label {
            Layout.fillWidth: true
            text: dialog.hint
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            opacity: 0.7
            font.pixelSize: 12
        }
        ScrollView {
            Layout.fillWidth: true
            Layout.preferredHeight: 160

            TextArea {
                id: editor

                font.family: "monospace"
                font.pixelSize: 13
                wrapMode: TextEdit.NoWrap
                selectByMouse: true
                persistentSelection: true
                inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText

                TextTools { edit: editor }
            }
        }
        Label {
            id: refusal

            Layout.fillWidth: true
            visible: text !== ""
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
            color: Material.color(Material.Red)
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
            text: qsTr("Сохранить")
            onClicked: {
                refusal.text = dialog.apply(editor.text)
                if (refusal.text === "")
                    dialog.close()
            }
        }
    }
}
