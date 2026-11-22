import QtQuick
import QtQuick.Controls.Material

// «Сканировать QR» рядом с полем, куда вставляют ссылку. Сканер держит
// главное окно; без модуля Qt Multimedia кнопки нет вовсе — показывать
// то, что не сработает, незачем.
Button {
    id: button

    signal scanned(string text)

    readonly property var host: Window.window

    flat: true
    visible: host !== null && host.canScan === true
    text: qsTr("Сканировать QR")
    onClicked: host.scanQr(text => button.scanned(text))
}
