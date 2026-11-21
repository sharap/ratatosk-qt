import QtQuick
import QtQuick.Controls.Material

// Лицо: картинка, а без неё — первая буква имени на цветной подложке.
// У группы углы скруглены, а не круг: отличить её можно не читая.
//
// Картинка обрезается по форме один раз, при рисовании на холсте, и дальше
// это обычная текстура. Прежде её обрезал эффект с двумя слоями на каждое
// лицо: на слабом видеоядре это дорого, а лицо, появившееся после создания
// элемента, эффект не подхватывал вовсе — оно оставалось прозрачным
// до перезапуска.
Item {
    id: avatar

    property string source: ""
    property string name: ""
    property bool group: false
    property int size: 44
    // Подложка под букву. На заголовке окна цвет темы слился бы с фоном —
    // там её задают темнее.
    property color backdrop: Material.accent
    readonly property real radius: group ? size * 0.27 : size / 2
    // Нарисована ли картинка: до этого видна буква.
    property bool pictured: false

    implicitWidth: size
    implicitHeight: size

    onSourceChanged: {
        pictured = false
        if (source !== "")
            canvas.loadImage(source)
        canvas.requestPaint()
    }
    onRadiusChanged: canvas.requestPaint()

    // Только ради пропорций картинки: холст их не сообщает. Разбирается
    // в уменьшенном виде, на экран не выводится.
    Image {
        id: probe

        visible: false
        source: avatar.source
        sourceSize.width: 64
        sourceSize.height: 64
        fillMode: Image.PreserveAspectFit
        onImplicitWidthChanged: canvas.requestPaint()
        onImplicitHeightChanged: canvas.requestPaint()
    }

    Rectangle {
        anchors.fill: parent
        visible: !avatar.pictured
        radius: avatar.radius
        color: avatar.backdrop

        Label {
            anchors.centerIn: parent
            text: avatar.name.trim().charAt(0).toUpperCase()
            color: "white"
            font.pixelSize: avatar.size * 0.42
        }
    }

    Canvas {
        id: canvas

        // Точек на холсте — по плотности экрана: иначе на телефоне мыльно.
        readonly property real density: Screen.devicePixelRatio

        anchors.fill: parent
        visible: avatar.pictured
        canvasSize: Qt.size(Math.ceil(width * density), Math.ceil(height * density))
        onImageLoaded: requestPaint()
        Component.onCompleted: if (avatar.source !== "") loadImage(avatar.source)

        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            if (avatar.source === "" || !isImageLoaded(avatar.source))
                return
            const side = canvasSize.width
            const radius = avatar.radius * density
            // Форма: круг или скруглённый квадрат.
            ctx.beginPath()
            ctx.moveTo(radius, 0)
            ctx.arcTo(side, 0, side, side, radius)
            ctx.arcTo(side, side, 0, side, radius)
            ctx.arcTo(0, side, 0, 0, radius)
            ctx.arcTo(0, 0, side, 0, radius)
            ctx.closePath()
            ctx.clip()
            const wide = probe.implicitWidth, tall = probe.implicitHeight
            const square = Math.min(wide, tall)
            if (square <= 0)
                return
            // Рисуется вся картинка, растянутая так, что короткая сторона
            // равна стороне формы; выступающее отрезает форма.
            const across = side * wide / square, down = side * tall / square
            ctx.drawImage(avatar.source, (side - across) / 2, (side - down) / 2, across, down)
            avatar.pictured = true
        }
    }
}
