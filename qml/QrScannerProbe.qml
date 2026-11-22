import QtQuick
import QtMultimedia

// Что приложению известно о камере. Грузится — значит, модуль
// Qt Multimedia в системе есть; сколько камер он видит, говорит `cameras`
// (и скажет заново, когда камеру подключат). Саму камеру это не включает.
Item {
    readonly property int cameras: devices.videoInputs.length

    MediaDevices { id: devices }
}
