import QtQuick
import QtMultimedia

// Проигрывание голосового. В отдельном файле и грузится через Loader:
// модуля QtMultimedia в системе может не быть, и переписка от этого
// ломаться не должна.
Item {
    id: box

    // Какое вложение сейчас в плеере; пусто — никакое.
    property string fileId: ""
    readonly property bool playing: player.playbackState === MediaPlayer.PlayingState
    readonly property real position: player.duration > 0 ? player.position / player.duration : 0
    signal failed(string reason)

    function play(fileId, path) {
        box.fileId = fileId
        player.source = "file://" + path
        player.play()
    }
    function toggle() {
        if (playing)
            player.pause()
        else
            player.play()
    }
    function stop() {
        player.stop()
        player.source = ""
        fileId = ""
    }

    MediaPlayer {
        id: player

        audioOutput: AudioOutput {}
        // Доиграло до конца — плеер свободен.
        onMediaStatusChanged: if (mediaStatus === MediaPlayer.EndOfMedia) box.fileId = ""
        onErrorOccurred: (error, text) => {
            box.fileId = ""
            box.failed(text)
        }
    }
}
