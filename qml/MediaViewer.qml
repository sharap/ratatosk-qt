import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import QtQuick.Templates as T

// Просмотр картинки поверх окна: масштаб колесом или щипком, сдвиг пальцем.
Popup {
    id: viewer

    property string name: ""
    property string path: ""
    signal saveRequested()

    function show(name, path) {
        viewer.name = name
        viewer.path = path
        photo.scale = 1
        photo.x = Qt.binding(() => (stage.width - photo.width) / 2)
        photo.y = Qt.binding(() => (stage.height - photo.height) / 2)
        open()
    }
    function zoom(factor) {
        photo.scale = Math.max(0.2, Math.min(8, photo.scale * factor))
    }

    parent: T.Overlay.overlay
    width: parent.width
    height: parent.height
    padding: 0
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    onClosed: path = ""

    background: Rectangle { color: "#e6000000" }

    Item {
        id: stage

        anchors.fill: parent
        clip: true

        Image {
            id: photo

            // Вписана в окно; дальше — масштаб человека.
            width: Math.min(stage.width, implicitWidth > 0 ? implicitWidth : stage.width)
            height: implicitWidth > 0 ? width * implicitHeight / implicitWidth : stage.height
            source: viewer.path !== "" ? "file://" + viewer.path : ""
            // Декодер не раздувает память под картинку больше экрана вчетверо.
            sourceSize.width: stage.width * 4
            sourceSize.height: stage.height * 4
            fillMode: Image.PreserveAspectFit
            autoTransform: true
            asynchronous: true

            DragHandler {}
            // Без поворота. Не `rotationAxis`: он появился только в Qt 6.5.
            PinchHandler { minimumRotation: 0; maximumRotation: 0 }
        }
        Label {
            anchors.centerIn: parent
            visible: photo.status === Image.Error
            text: qsTr("Не удалось прочитать картинку")
            color: "white"
        }
        BusyIndicator {
            anchors.centerIn: parent
            running: photo.status === Image.Loading
        }
        WheelHandler {
            onWheel: event => viewer.zoom(event.angleDelta.y > 0 ? 1.15 : 1 / 1.15)
        }
        TapHandler {
            onDoubleTapped: photo.scale = photo.scale > 1.01 ? 1 : 2
        }
    }

    RowLayout {
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: 8
        spacing: 4

        Label {
            Layout.fillWidth: true
            Layout.leftMargin: 8
            text: viewer.name
            textFormat: Text.PlainText
            color: "white"
            elide: Text.ElideMiddle
        }
        component Tool: ToolButton {
            Material.foreground: "white"
            font.pixelSize: 20
            ToolTip.visible: hovered
        }
        Tool {
            text: "−"
            ToolTip.text: qsTr("Уменьшить")
            onClicked: viewer.zoom(1 / 1.25)
        }
        Tool {
            text: "+"
            ToolTip.text: qsTr("Увеличить")
            onClicked: viewer.zoom(1.25)
        }
        Tool {
            text: "⤓"
            ToolTip.text: qsTr("Сохранить как файл")
            onClicked: viewer.saveRequested()
        }
        Tool {
            text: "✕"
            ToolTip.text: qsTr("Закрыть")
            onClicked: viewer.close()
        }
    }
}
