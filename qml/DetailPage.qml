import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts

// Рамка экранов справа: заголовок с «назад» и прокручиваемая колонка.
Page {
    id: page

    default property alias content: column.data
    property bool showBack: false
    signal back()

    header: ToolBar {
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: page.showBack ? 4 : 16

            ToolButton {
                visible: page.showBack
                text: "←"
                font.pixelSize: 20
                onClicked: page.back()
            }
            Label {
                Layout.fillWidth: true
                text: page.title
                font.pixelSize: 18
                elide: Text.ElideRight
            }
        }
    }

    Flickable {
        anchors.fill: parent
        contentHeight: column.implicitHeight + 32
        clip: true

        ScrollBar.vertical: ScrollBar {}

        ColumnLayout {
            id: column

            width: Math.min(parent.width - 32, 520)
            x: (parent.width - width) / 2
            y: 16
            spacing: 12
        }
    }
}
