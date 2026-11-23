import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import QtMultimedia
import QtQuick.Templates as T

// Просмотр видеосообщения поверх окна. Грузится через Loader — см. Player.qml.
Popup {
    id: viewer

    signal failed(string reason)

    function show(path) {
        player.source = "file://" + path
        open()
        player.play()
    }

    parent: T.Overlay.overlay
    width: parent.width
    height: parent.height
    padding: 0
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    onClosed: {
        player.stop()
        player.source = ""
    }

    background: Rectangle { color: "#e6000000" }

    MediaPlayer {
        id: player

        audioOutput: AudioOutput {}
        videoOutput: screen
        onErrorOccurred: (error, text) => {
            viewer.close()
            viewer.failed(text)
        }
    }
    VideoOutput {
        id: screen

        anchors.fill: parent
        anchors.margins: 16

        TapHandler {
            onTapped: player.playbackState === MediaPlayer.PlayingState ? player.pause() : player.play()
        }
    }
    Label {
        anchors.centerIn: parent
        visible: player.playbackState !== MediaPlayer.PlayingState
        text: "▶"
        color: "white"
        font.pixelSize: 64
        opacity: 0.8
    }
    ProgressBar {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        value: player.duration > 0 ? player.position / player.duration : 0
    }
    ToolButton {
        anchors.top: parent.top
        anchors.right: parent.right
        anchors.margins: 8
        text: "✕"
        font.pixelSize: 20
        Material.foreground: "white"
        onClicked: viewer.close()
    }
}
