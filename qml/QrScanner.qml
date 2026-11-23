import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import QtMultimedia
import chat.ratatosk.qt
import QtQuick.Templates as T

// Сканер QR-кода камерой. Грузится через Loader — см. Player.qml: без
// модуля Qt Multimedia приложение обязано работать, просто без сканера.
//
// Кадр разбирается на этом же устройстве и нигде не сохраняется; камера
// работает, только пока окно сканера открыто.
Popup {
    id: scanner

    signal scanned(string text)

    readonly property var cameras: devices.videoInputs
    property int cameraIndex: 0
    property string trouble: ""

    function start() {
        trouble = ""
        // Задняя камера, если она названа: код показывают ей, а не себе.
        let back = -1
        for (let i = 0; i < cameras.length; i++)
            if (cameras[i].position === CameraDevice.BackFace)
                back = i
        cameraIndex = back >= 0 ? back : 0
        open()
    }

    parent: T.Overlay.overlay
    width: parent.width
    height: parent.height
    padding: 0
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape

    background: Rectangle { color: "black" }

    MediaDevices { id: devices }
    Scanner { id: reader }

    CaptureSession {
        camera: Camera {
            id: camera

            // Камера включена, только пока сканер на экране.
            active: scanner.visible && scanner.cameras.length > 0
            cameraDevice: scanner.cameras.length > 0
                ? scanner.cameras[Math.min(scanner.cameraIndex, scanner.cameras.length - 1)]
                : devices.defaultVideoInput
            focusMode: Camera.FocusModeAutoNear
            onErrorOccurred: (error, text) => scanner.trouble = text
        }
        videoOutput: view
    }

    VideoOutput {
        id: view

        anchors.fill: parent
        fillMode: VideoOutput.PreserveAspectCrop
    }

    // Рамка: куда подносить код.
    Rectangle {
        anchors.centerIn: parent
        width: Math.min(parent.width, parent.height) * 0.7
        height: width
        radius: 12
        color: "transparent"
        border.width: 3
        border.color: Material.accent
        visible: camera.active && scanner.trouble === ""
    }

    // Кадр уменьшается перед разбором: коду хватает, а разбор быстрее.
    Timer {
        interval: 350
        repeat: true
        running: scanner.visible && camera.active && scanner.trouble === ""
        property bool busy: false
        onTriggered: {
            if (busy || view.width <= 0 || view.height <= 0)
                return
            busy = true
            const side = 480 / Math.max(view.width, view.height)
            const grabbed = view.grabToImage(result => {
                busy = false
                if (!scanner.visible)
                    return
                const text = reader.decode(result.image)
                if (text !== "") {
                    scanner.close()
                    scanner.scanned(text)
                }
            }, Qt.size(Math.max(1, Math.round(view.width * side)), Math.max(1, Math.round(view.height * side))))
            if (!grabbed)
                busy = false
        }
    }

    ColumnLayout {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 16
        spacing: 8

        Label {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            color: "white"
            text: scanner.cameras.length === 0 ? qsTr("Камера не найдена. Ссылку можно вставить текстом.")
                : scanner.trouble !== "" ? qsTr("Камера не включилась: %1").arg(scanner.trouble)
                    : qsTr("Наведите камеру на QR-код")
            background: Rectangle { color: "#99000000"; radius: 8 }
            padding: 8
        }
        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            spacing: 12

            Button {
                visible: scanner.cameras.length > 1
                text: qsTr("Другая камера")
                onClicked: {
                    scanner.trouble = ""
                    scanner.cameraIndex = (scanner.cameraIndex + 1) % scanner.cameras.length
                }
            }
            Button {
                text: qsTr("Закрыть")
                onClicked: scanner.close()
            }
        }
    }
}
