import QtQuick
import QtTest
import "../qml"

// Заливка силуэта: цвет ложится только туда, где картинка непрозрачна.
Item {
    width: 200; height: 100

    Rectangle { anchors.fill: parent; color: "black" }
    Tinted {
        id: tinted

        anchors.fill: parent
        color: "#ff0000"
        // 8×4: левая половина белая, правая прозрачная.
        source: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAgAAAAECAYAAACzzX7wAAAAEklEQVR4nGP4jwkYkDED7RUAAFy/b5GExLdlAAAAAElFTkSuQmCC"
    }

    TestCase {
        name: "Tinted"; when: windowShown

        function test_colour_follows_the_silhouette() {
            tryVerify(() => tinted.isImageLoaded(tinted.source))
            wait(100)
            let image = grabImage(tinted.parent)
            compare(image.pixel(40, 50), Qt.rgba(1, 0, 0, 1), "залитая половина")
            compare(image.pixel(160, 50), Qt.rgba(0, 0, 0, 1), "прозрачная половина")

            tinted.color = "#00ff00"
            wait(100)
            image = grabImage(tinted.parent)
            compare(image.pixel(40, 50), Qt.rgba(0, 1, 0, 1), "новый цвет")
            compare(image.pixel(160, 50), Qt.rgba(0, 0, 0, 1), "прозрачная половина")
        }
    }
}
