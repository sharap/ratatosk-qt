import QtQuick
import QtQuick.Dialogs

// Выбор картинки с QR-кодом. Отдельным файлом: окно выбора файлов
// поднимается по просьбе, а не при запуске.
FileDialog {
    title: qsTr("Картинка с QR-кодом")
    nameFilters: [qsTr("Картинки") + " (*.png *.jpg *.jpeg *.webp *.bmp)"]
}
