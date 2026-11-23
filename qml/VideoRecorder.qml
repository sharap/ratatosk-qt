import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import QtMultimedia
import QtQuick.Templates as T

// Запись видеосообщения (кружочка). Грузится через Loader — см. Player.qml.
//
// Камеру и микрофон держит Qt Multimedia; сюда пишется черновик, а квадрат,
// размер и имя с длительностью ему придаёт подготовка (voice.rs). Камера
// работает, только пока это окно открыто.
Popup {
    id: recorder

    // Куда писать черновик — путь называет вызывающий.
    property string draft: ""
    // Дольше не пишем — как в приложении для Android.
    readonly property int limitMs: 5 * 60 * 1000

    signal recorded(string path)
    signal failed(string reason)

    readonly property var cameras: devices.videoInputs
    property int cameraIndex: 0
    property string trouble: ""
    readonly property bool recording: capture.recorderState === MediaRecorder.RecordingState
    // Запись остановлена затем, чтобы отправить, а не бросить.
    property bool keep: false

    function start(path) {
        draft = path
        trouble = ""
        keep = false
        cameraIndex = 0
        open()
    }
    function clock(ms) {
        const seconds = Math.floor(ms / 1000)
        return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0")
    }
    function finish(send) {
        keep = send
        if (recording)
            capture.stop()
        else
            close()
    }

    parent: T.Overlay.overlay
    width: parent.width
    height: parent.height
    padding: 0
    modal: true
    focus: true
    closePolicy: Popup.NoAutoClose

    background: Rectangle { color: "#f0000000" }

    onClosed: {
        if (recording)
            capture.stop()
    }

    MediaDevices { id: devices }

    CaptureSession {
        camera: Camera {
            id: camera

            active: recorder.visible && recorder.cameras.length > 0
            cameraDevice: recorder.cameras.length > 0
                ? recorder.cameras[Math.min(recorder.cameraIndex, recorder.cameras.length - 1)]
                : devices.defaultVideoInput
            onErrorOccurred: (error, text) => recorder.trouble = text
        }
        audioInput: AudioInput {}
        recorder: MediaRecorder {
            id: capture

            outputLocation: "file://" + recorder.draft
            quality: MediaRecorder.NormalQuality
            mediaFormat {
                fileFormat: MediaFormat.MPEG4
                videoCodec: MediaFormat.VideoCodec.H264
                audioCodec: MediaFormat.AudioCodec.AAC
            }
            onDurationChanged: {
                if (duration >= recorder.limitMs && recorder.recording)
                    recorder.finish(true)
            }
            onRecorderStateChanged: {
                if (recorderState !== MediaRecorder.StoppedState || recorder.draft === "")
                    return
                // Остановилась: либо отправляем, либо человек передумал.
                const path = recorder.draft
                const send = recorder.keep
                recorder.keep = false
                recorder.close()
                if (send)
                    recorder.recorded(path)
                else
                    recorder.failed("")
            }
            onErrorOccurred: (error, text) => {
                recorder.trouble = text
                recorder.keep = false
            }
        }
        videoOutput: view
    }

    // Кружок: квадратное окно на кадр, углы закрыты.
    Item {
        id: lens

        anchors.centerIn: parent
        anchors.verticalCenterOffset: -40
        width: Math.min(parent.width - 48, parent.height - 220, 420)
        height: width

        VideoOutput {
            id: view

            anchors.fill: parent
            fillMode: VideoOutput.PreserveAspectCrop
        }
        // Углы закрашены поверх кадра: так кружок выходит без слоёв и масок.
        Canvas {
            anchors.fill: parent
            onWidthChanged: requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                ctx.fillStyle = "#000000"
                ctx.beginPath()
                ctx.rect(0, 0, width, height)
                ctx.arc(width / 2, height / 2, width / 2, 0, 2 * Math.PI, true)
                ctx.fill("evenodd")
            }
        }
        Rectangle {
            anchors.fill: parent
            radius: width / 2
            color: "transparent"
            border.width: 3
            border.color: recorder.recording ? Material.color(Material.Red) : Material.accent
        }
    }

    ColumnLayout {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 20
        spacing: 10

        Label {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            color: "white"
            font.pixelSize: recorder.recording ? 20 : 14
            text: recorder.cameras.length === 0 ? qsTr("Камера не найдена")
                : recorder.trouble !== "" ? qsTr("Записать не вышло: %1").arg(recorder.trouble)
                    : recorder.recording ? "● " + recorder.clock(capture.duration)
                        : qsTr("Видеосообщение: нажмите «Записать»")
        }
        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            spacing: 12

            Button {
                text: qsTr("Отмена")
                onClicked: recorder.finish(false)
            }
            Button {
                visible: recorder.cameras.length > 1 && !recorder.recording
                text: qsTr("Другая камера")
                onClicked: {
                    recorder.trouble = ""
                    recorder.cameraIndex = (recorder.cameraIndex + 1) % recorder.cameras.length
                }
            }
            Button {
                highlighted: true
                visible: !recorder.recording
                enabled: camera.active && recorder.cameras.length > 0
                text: qsTr("Записать")
                onClicked: {
                    recorder.trouble = ""
                    capture.record()
                }
            }
            Button {
                highlighted: true
                visible: recorder.recording
                text: qsTr("Отправить")
                onClicked: recorder.finish(true)
            }
        }
    }
}
