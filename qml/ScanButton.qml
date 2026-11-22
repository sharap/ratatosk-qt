import QtQuick
import QtQuick.Controls.Material

// Снять ссылку с QR-кода — камерой или с картинки. Ставится рядом с полем,
// куда ссылку вставляют. Сканер и выбор файла держит главное окно.
//
// Камера предлагается, только когда она есть (см. `hasCamera` в Main.qml);
// картинка — всегда: снимок или скриншот с кодом годится и там, где
// приложению камера недоступна.
Flow {
    id: buttons

    signal scanned(string text)

    readonly property var host: Window.window

    spacing: 4
    visible: host !== null && host.scanFile !== undefined

    Button {
        flat: true
        visible: buttons.host !== null && buttons.host.canScan === true
        text: qsTr("Сканировать QR")
        onClicked: buttons.host.scanQr(text => buttons.scanned(text))
    }
    Button {
        flat: true
        text: qsTr("QR из картинки")
        onClicked: buttons.host.scanFile(text => buttons.scanned(text))
    }
}
