import QtQuick
import chat.ratatosk.qt

// QR-код: тёмное на светлом при любой теме и с полями вокруг — без них
// и с перевёрнутыми цветами сканеры его не берут.
Rectangle {
    id: code

    property string text: ""
    // Строки из «1» и «0»; пусто — текст в код не поместился.
    readonly property var rows: text === "" ? [] : Session.qr(text).split("\n").filter(row => row !== "")
    readonly property bool fits: rows.length > 0
    // Поле вокруг кода — четыре клетки, как велит стандарт.
    readonly property int quiet: 4

    color: "white"
    implicitWidth: 280
    implicitHeight: 280

    onRowsChanged: canvas.requestPaint()

    Canvas {
        id: canvas

        anchors.fill: parent
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()

        onPaint: {
            const ctx = getContext("2d")
            ctx.fillStyle = "white"
            ctx.fillRect(0, 0, width, height)
            const count = code.rows.length
            if (count === 0)
                return
            // Клетка — целое число точек: дробные края размываются,
            // и код читается хуже.
            const cell = Math.max(1, Math.floor(Math.min(width, height) / (count + 2 * code.quiet)))
            const left = Math.floor((width - cell * count) / 2)
            const top = Math.floor((height - cell * count) / 2)
            ctx.fillStyle = "black"
            for (let y = 0; y < count; y++) {
                const row = code.rows[y]
                for (let x = 0; x < row.length; x++) {
                    if (row.charAt(x) === "1")
                        ctx.fillRect(left + x * cell, top + y * cell, cell, cell)
                }
            }
        }
    }
}
