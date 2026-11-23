import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import QtQuick.Templates as T

// Выбор чата: куда переслать, с кем поделиться, кого пригласить.
Dialog {
    id: dialog

    property alias model: rows.model
    property string notice: ""
    property string emptyText: ""
    // Какой ролью строки отвечать и какие строки не показывать.
    property string answerRole: "chatId"
    property var hidden: []
    signal picked(string answer)

    parent: T.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(parent.width - 32, 420)
    height: Math.min(parent.height - 64, 520)
    modal: true
    standardButtons: Dialog.Cancel

    ColumnLayout {
        anchors.fill: parent

        Label {
            Layout.fillWidth: true
            visible: text !== ""
            text: dialog.notice
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            opacity: 0.7
            font.pixelSize: 12
        }
        ListView {
            id: rows

            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true

            delegate: ItemDelegate {
                id: row

                required property var model
                readonly property string answer: model[dialog.answerRole]
                readonly property bool shown: dialog.hidden.indexOf(answer) < 0

                width: ListView.view.width
                height: shown ? 56 : 0
                visible: shown
                onClicked: {
                    dialog.picked(answer)
                    dialog.close()
                }

                contentItem: RowLayout {
                    spacing: 12

                    Avatar {
                        size: 36
                        source: row.model.avatar
                        name: row.model.title !== undefined ? row.model.title : row.model.name
                        group: row.model.group === true
                    }
                    Label {
                        Layout.fillWidth: true
                        text: row.model.title !== undefined ? row.model.title : row.model.name
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                    }
                }
            }

            Label {
                anchors.centerIn: parent
                width: parent.width - 32
                visible: rows.contentHeight === 0
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                opacity: 0.7
                text: dialog.emptyText
            }
        }
    }
}
