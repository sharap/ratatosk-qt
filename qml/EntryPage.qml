import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

// Общая рамка экранов входа: узкая колонка по центру, которая
// прокручивается, когда экран мал или половину его заняла клавиатура.
Page {
    id: page

    default property alias content: column.data
    property string heading: ""
    property string caption: ""

    Flickable {
        anchors.fill: parent
        contentHeight: column.implicitHeight + 48
        clip: true

        ColumnLayout {
            id: column

            width: Math.min(parent.width - 32, 420)
            x: (parent.width - width) / 2
            y: 24
            spacing: 12

            Label {
                Layout.fillWidth: true
                visible: text !== ""
                text: page.heading
                font.pixelSize: 28
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
            }
            Label {
                Layout.fillWidth: true
                Layout.bottomMargin: 12
                visible: text !== ""
                text: page.caption
                opacity: 0.7
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
            }
        }
    }
}
