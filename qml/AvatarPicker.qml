import QtQuick
import QtQuick.Controls.Material
import QtQuick.Dialogs
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Выбор картинки для лица: файл, квадратная рамка, сдвиг и масштаб.
// Готовая картинка сохраняется во временный файл и отдаётся в `apply`,
// которая отвечает пустой строкой или текстом отказа.
Item {
    id: picker

    property string title: qsTr("Сменить картинку")
    property var apply: null
    signal refused(string reason)

    // От большего к меньшему: не уложилась в предел ядра — пробуем мельче.
    readonly property var sides: [512, 384, 256, 160]

    function open() {
        files.open()
    }

    function save(attempt) {
        frame.grabToImage(result => {
            const path = Session.tempFile("avatar.jpg")
            if (!result.saveToFile(path)) {
                picker.refused(qsTr("Картинка не сохранилась"))
                return
            }
            const reason = picker.apply(path)
            if (reason !== "" && attempt + 1 < picker.sides.length)
                return picker.save(attempt + 1)
            if (reason !== "")
                picker.refused(reason)
            crop.close()
        }, Qt.size(picker.sides[attempt], picker.sides[attempt]))
    }

    FileDialog {
        id: files

        title: picker.title
        nameFilters: [qsTr("Картинки") + " (*.png *.jpg *.jpeg *.webp *.bmp)"]
        onAccepted: {
            photo.source = selectedFile
            crop.open()
        }
    }

    Dialog {
        id: crop

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        title: picker.title
        onClosed: Qt.callLater(() => photo.source = "")

        ColumnLayout {
            spacing: 12

            Rectangle {
                id: frame

                readonly property int side: Math.min(280, crop.parent.width - 96)

                Layout.preferredWidth: side
                Layout.preferredHeight: side
                Layout.alignment: Qt.AlignHCenter
                color: "black"
                clip: true

                Image {
                    id: photo

                    // Меньшая сторона заполняет рамку, масштаб растёт от неё.
                    // Размер берётся у загруженной картинки (implicit*):
                    // sourceSize ниже — это просьба декодеру, а не её размер.
                    readonly property real fit: implicitWidth > 0
                        ? frame.side / Math.min(implicitWidth, implicitHeight) : 1
                    property real zoom: 1

                    width: implicitWidth * fit * zoom
                    height: implicitHeight * fit * zoom
                    autoTransform: true
                    // Снимок с камеры бывает крупнее наибольшей текстуры
                    // слабого видеоядра — тогда вместо него чёрный квадрат.
                    sourceSize.width: 2048
                    sourceSize.height: 2048
                    onStatusChanged: {
                        if (status === Image.Ready) {
                            zoom = 1
                            x = (frame.side - width) / 2
                            y = (frame.side - height) / 2
                        }
                    }
                    // Рамка всегда закрыта картинкой.
                    function settle() {
                        x = Math.min(0, Math.max(frame.side - width, x))
                        y = Math.min(0, Math.max(frame.side - height, y))
                    }
                    onWidthChanged: settle()
                    onXChanged: settle()
                    onYChanged: settle()

                    DragHandler {}
                }
                WheelHandler {
                    onWheel: event => zoomer.value += event.angleDelta.y / 1200
                }
            }
            Slider {
                id: zoomer

                Layout.fillWidth: true
                from: 1
                to: 4
                value: 1
                onValueChanged: {
                    // Масштаб — вокруг середины рамки.
                    const cx = (frame.side / 2 - photo.x) / photo.width
                    const cy = (frame.side / 2 - photo.y) / photo.height
                    photo.zoom = value
                    photo.x = frame.side / 2 - cx * photo.width
                    photo.y = frame.side / 2 - cy * photo.height
                }
            }
        }

        footer: DialogButtonBox {
            Button {
                flat: true
                text: qsTr("Отмена")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
            Button {
                flat: true
                enabled: photo.status === Image.Ready
                text: qsTr("Сохранить")
                // Окно закроется само, когда рамка снята: у закрытого
                // снимать нечего.
                onClicked: picker.save(0)
            }
        }
    }
}
