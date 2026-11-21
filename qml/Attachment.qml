import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

// Одно вложение в сообщении: что это, в каком оно состоянии и что с ним
// можно сделать прямо сейчас.
ColumnLayout {
    id: item

    // Поля из модели: идентификатор, имя, размер, входящее, принято,
    // получено целиком, получено кусков, всего кусков, есть превью.
    required property var fields
    required property Files files
    // Живой ход передач по идентификатору — ведёт экран чата.
    property var receivingOf: ({})
    property var sendingOf: ({})
    property var stalledOf: ({})
    property var savingOf: ({})

    signal openRequested(string fileId, string name)
    signal saveRequested(string fileId, string name)
    signal refused(string reason)

    readonly property string fileId: fields[0]
    readonly property string name: fields[1]
    readonly property double size: Number(fields[2])
    readonly property bool incoming: fields[3] === "1"
    readonly property bool accepted: fields[4] === "1"
    readonly property bool complete: fields[5] === "1"
    readonly property bool hasPreview: fields[8] === "1"
    // Доля из события свежее снимка в модели; без события — по кускам.
    readonly property double received: receivingOf[fileId] !== undefined
        ? receivingOf[fileId]
        : Number(fields[7]) > 0 ? Number(fields[6]) / Number(fields[7]) : 0
    readonly property bool picture: files.isImage(name)

    function sizeText(bytes) {
        if (bytes < 1024)
            return qsTr("%1 Б").arg(bytes)
        if (bytes < 1048576)
            return qsTr("%1 КБ").arg((bytes / 1024).toFixed(1))
        if (bytes < 1073741824)
            return qsTr("%1 МБ").arg((bytes / 1048576).toFixed(1))
        return qsTr("%1 ГБ").arg((bytes / 1073741824).toFixed(1))
    }
    function percent(share) {
        return Math.round(share * 100)
    }

    spacing: 4

    // Превью приготовил отправитель. Декодируем сразу в размер показа:
    // чужая картинка может быть любой величины.
    Image {
        id: thumbnail

        Layout.maximumWidth: 260
        Layout.maximumHeight: 260
        Layout.preferredWidth: Math.min(260, implicitWidth)
        Layout.preferredHeight: implicitWidth > 0 ? Layout.preferredWidth * implicitHeight / implicitWidth : 0
        visible: item.hasPreview && item.picture && status === Image.Ready
        source: item.hasPreview && item.picture ? item.files.preview(item.fileId) : ""
        sourceSize.width: 520
        sourceSize.height: 520
        fillMode: Image.PreserveAspectFit
        asynchronous: true

        TapHandler {
            enabled: item.complete
            onTapped: item.openRequested(item.fileId, item.name)
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: 8

        Label {
            text: item.picture ? "🖼" : "📎"
            font.pixelSize: 18
        }
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Label {
                Layout.fillWidth: true
                text: item.name
                textFormat: Text.PlainText
                font.pixelSize: 14
                elide: Text.ElideMiddle
            }
            Label {
                Layout.fillWidth: true
                text: {
                    const size = item.sizeText(item.size)
                    if (item.savingOf[item.fileId] !== undefined && item.savingOf[item.fileId] < 1)
                        return size + " · " + qsTr("Сохранение: %1%").arg(item.percent(item.savingOf[item.fileId]))
                    if (!item.incoming) {
                        const sent = item.sendingOf[item.fileId]
                        return sent !== undefined && sent < 1
                            ? size + " · " + qsTr("Отдаётся: %1%").arg(item.percent(sent)) : size
                    }
                    if (item.complete)
                        return size
                    if (item.accepted)
                        return size + " · " + qsTr("Получение: %1%").arg(item.percent(item.received))
                    return item.received > 0
                        ? size + " · " + qsTr("Остановлено на %1%").arg(item.percent(item.received)) : size
                }
                opacity: 0.7
                font.pixelSize: 12
                elide: Text.ElideRight
            }
        }
    }

    ProgressBar {
        Layout.fillWidth: true
        visible: item.incoming && item.accepted && !item.complete
        value: item.received
    }
    // Передача стоит — слова ядра о причине.
    Label {
        Layout.fillWidth: true
        visible: text !== "" && !item.complete
        text: item.stalledOf[item.fileId] !== undefined ? item.stalledOf[item.fileId] : ""
        textFormat: Text.PlainText
        color: Material.color(Material.Orange)
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }

    Flow {
        Layout.fillWidth: true
        spacing: 4

        component Act: Button {
            flat: true
            focusPolicy: Qt.NoFocus
            padding: 6
            font.pixelSize: 13
        }

        Act {
            visible: item.incoming && !item.accepted && !item.complete
            text: item.received > 0 ? qsTr("Продолжить приём") : qsTr("Принять")
            onClicked: item.refused(item.files.accept(item.fileId))
        }
        Act {
            visible: item.incoming && !item.accepted && !item.complete
            text: qsTr("Отклонить")
            onClicked: item.refused(item.files.decline(item.fileId))
        }
        Act {
            visible: item.incoming && item.accepted && !item.complete
            text: qsTr("Остановить приём")
            onClicked: item.refused(item.files.pause(item.fileId))
        }
        Act {
            visible: item.complete
            text: qsTr("Открыть")
            onClicked: item.openRequested(item.fileId, item.name)
        }
        Act {
            visible: item.complete
            text: qsTr("Сохранить")
            onClicked: item.saveRequested(item.fileId, item.name)
        }
    }
}
