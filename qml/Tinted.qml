import QtQuick

// Картинка-силуэт, залитая одним цветом: от неё берётся только
// прозрачность. Рисуется на холсте — модуль QtQuick.Effects появился
// лишь в Qt 6.5, а приложение собирается и с 6.4 (Debian 12).
Canvas {
    id: tinted

    property string source: ""
    property color color: "white"

    onSourceChanged: {
        if (source !== "")
            loadImage(source)
        requestPaint()
    }
    onColorChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    onImageLoaded: requestPaint()
    Component.onCompleted: if (source !== "") loadImage(source)

    onPaint: {
        const ctx = getContext("2d")
        ctx.globalCompositeOperation = "source-over"
        ctx.clearRect(0, 0, width, height)
        if (source === "" || !isImageLoaded(source))
            return
        ctx.drawImage(source, 0, 0, width, height)
        // Заливка остаётся только там, где картинка непрозрачна.
        ctx.globalCompositeOperation = "source-in"
        ctx.fillStyle = color
        ctx.fillRect(0, 0, width, height)
        ctx.globalCompositeOperation = "source-over"
    }
}
