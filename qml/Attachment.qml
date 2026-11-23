import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

// Одно вложение в сообщении: что это, в каком оно состоянии и что с ним
// можно сделать прямо сейчас.
ColumnLayout {
    id: att

    // Поля из модели: идентификатор, имя, размер, входящее, принято,
    // получено целиком, получено кусков, всего кусков, есть превью.
    required property var fields
    required property Files files
    // Живой ход передач по идентификатору — ведёт экран чата.
    property var receivingOf: ({})
    property var sendingOf: ({})
    property var stalledOf: ({})
    property var savingOf: ({})

    // Голосовые и видеосообщения: разбор имени и то, что сейчас играет.
    required property Voice voice
    property string playingId: ""
    property bool playing: false
    property real playPosition: 0

    // voice, video или пусто — обычное вложение. Вид говорит, как показать;
    // формат проверяется перед проигрыванием.
    readonly property string kind: voice.kindOf(name)
    readonly property double durationMs: voice.durationOf(name)
    readonly property bool mine: playingId === fileId

    function clock(ms) {
        const seconds = Math.round(ms / 1000)
        return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0")
    }

    signal playRequested(string fileId, string name)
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
    //
    // Корень зовётся `att`, не `item`: внутри Loader `item` — его свойство.
    // Каждая часть вложения строится, только когда она нужна: вложение
    // бывает одного вида и в одном состоянии, а строилось всё сразу —
    // три вида показа и пять кнопок, — и прокрутка чата с файлами
    // на слабой машине платила за это на каждой строке.
    Loader {
        Layout.maximumWidth: 260
        Layout.maximumHeight: 260
        Layout.preferredWidth: item !== null ? Math.min(260, item.implicitWidth) : 0
        Layout.preferredHeight: item !== null && item.implicitWidth > 0 ? Layout.preferredWidth * item.implicitHeight / item.implicitWidth : 0
        active: att.kind === "" && att.hasPreview && att.picture
        visible: active && item !== null && item.status === Image.Ready

        sourceComponent: Image {
            source: att.files.previewRev >= 0 ? att.files.preview(att.fileId) : ""
            sourceSize.width: 520
            sourceSize.height: 520
            fillMode: Image.PreserveAspectFit
            asynchronous: true

            TapHandler {
                enabled: att.complete
                onTapped: att.openRequested(att.fileId, att.name)
            }
        }
    }

    // --- Голосовое: кнопка, волна, длительность --------------------------------
    Loader {
        Layout.fillWidth: true
        active: att.kind === "voice"
        visible: active

        sourceComponent: RowLayout {
        spacing: 8

        RoundButton {
            enabled: att.complete
            focusPolicy: Qt.NoFocus
            text: att.mine && att.playing ? "⏸" : "▶"
            font.pixelSize: 16
            ToolTip.visible: hovered
            ToolTip.text: att.mine && att.playing ? qsTr("Пауза") : qsTr("Слушать")
            onClicked: att.playRequested(att.fileId, att.name)
        }
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            // Волну нарисовал отправитель белым по прозрачному: красим
            // в цвет текста, сыгранную часть — в цвет темы.
            Item {
                Layout.fillWidth: true
                Layout.preferredWidth: 200
                Layout.preferredHeight: 36

                Image {
                    id: wave

                    anchors.fill: parent
                    visible: false
                    source: att.kind === "voice" && att.hasPreview && att.files.previewRev >= 0 ? att.files.preview(att.fileId) : ""
                    sourceSize.width: 480
                    sourceSize.height: 96
                    fillMode: Image.Stretch
                    asynchronous: true
                }
                Tinted {
                    anchors.fill: parent
                    visible: wave.status === Image.Ready
                    source: wave.source
                    color: Material.foreground
                    opacity: 0.45
                }
                // Сыгранная часть — только у записи, которая играет.
                Loader {
                    width: parent.width * att.playPosition
                    height: parent.height
                    clip: true
                    active: att.mine

                    sourceComponent: Item {
                        Tinted {
                            width: wave.width
                            height: wave.height
                            visible: wave.status === Image.Ready
                            source: wave.source
                            color: Material.accent
                        }
                    }
                }
                // Без волны — просто полоса хода.
                Loader {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width
                    active: wave.status !== Image.Ready && wave.status !== Image.Loading

                    sourceComponent: ProgressBar {
                        value: att.mine ? att.playPosition : 0
                    }
                }
            }
            Label {
                text: qsTr("Голосовое") + " · " + att.clock(att.durationMs)
                opacity: 0.7
                font.pixelSize: 12
            }
        }
        }
    }

    // --- Видеосообщение: круглая обложка -----------------------------------------
    Loader {
        Layout.preferredWidth: 200
        Layout.preferredHeight: 200
        active: att.kind === "video"
        visible: active

        sourceComponent: Item {
        // Круг вырезается на холсте, как у лица: эффект с маской держал
        // два слоя на каждый кружочек.
        Avatar {
            anchors.fill: parent
            size: 200
            backdrop: Qt.alpha(Material.foreground, 0.15)
            source: att.hasPreview && att.files.previewRev >= 0 ? att.files.preview(att.fileId) : ""
        }
        Rectangle {
            anchors.centerIn: parent
            width: 56
            height: 56
            radius: 28
            color: "#99000000"
            opacity: att.complete ? 1 : 0.4

            Label {
                anchors.centerIn: parent
                text: "▶"
                color: "white"
                font.pixelSize: 24
            }
        }
        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 10
            padding: 3
            text: att.clock(att.durationMs)
            color: "white"
            font.pixelSize: 12
            background: Rectangle { radius: 8; color: "#99000000" }
        }
        TapHandler {
            enabled: att.complete
            onTapped: att.playRequested(att.fileId, att.name)
        }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        // У записи вместо имени файла — её вид: сырое имя нигде не показываем.
        visible: att.kind !== "voice"
        spacing: 8

        Label {
            text: att.kind === "video" ? "🎬" : att.picture ? "🖼" : "📎"
            font.pixelSize: 18
        }
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Label {
                Layout.fillWidth: true
                text: att.kind === "video" ? qsTr("Видеосообщение") : att.name
                textFormat: Text.PlainText
                font.pixelSize: 14
                elide: Text.ElideMiddle
            }
            Label {
                Layout.fillWidth: true
                text: {
                    const size = att.sizeText(att.size)
                    if (att.savingOf[att.fileId] !== undefined && att.savingOf[att.fileId] < 1)
                        return size + " · " + qsTr("Сохранение: %1%").arg(att.percent(att.savingOf[att.fileId]))
                    if (!att.incoming) {
                        const sent = att.sendingOf[att.fileId]
                        return sent !== undefined && sent < 1
                            ? size + " · " + qsTr("Отдаётся: %1%").arg(att.percent(sent)) : size
                    }
                    if (att.complete)
                        return size
                    if (att.accepted)
                        return size + " · " + qsTr("Получение: %1%").arg(att.percent(att.received))
                    return att.received > 0
                        ? size + " · " + qsTr("Остановлено на %1%").arg(att.percent(att.received)) : size
                }
                opacity: 0.7
                font.pixelSize: 12
                elide: Text.ElideRight
            }
        }
    }

    Loader {
        Layout.fillWidth: true
        active: att.incoming && att.accepted && !att.complete
        visible: active

        sourceComponent: ProgressBar {
            value: att.received
        }
    }
    // Передача стоит — слова ядра о причине.
    Label {
        Layout.fillWidth: true
        visible: text !== "" && !att.complete
        text: att.stalledOf[att.fileId] !== undefined ? att.stalledOf[att.fileId] : ""
        textFormat: Text.PlainText
        color: Material.color(Material.Orange)
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }

    Flow {
        Layout.fillWidth: true
        spacing: 4

        // Кнопка строится, только когда показана.
        component Act: Loader {
            id: act

            property bool shown: false
            property string text: ""
            signal clicked()

            active: shown
            visible: shown

            // Обёртка названа явно: во встроенном компоненте Qt 6.4
            // сама её не подставляет.
            sourceComponent: Component {
                Button {
                    flat: true
                    focusPolicy: Qt.NoFocus
                    padding: 6
                    font.pixelSize: 13
                    text: act.text
                    onClicked: act.clicked()
                }
            }
        }

        Act {
            shown: att.incoming && !att.accepted && !att.complete
            text: att.received > 0 ? qsTr("Продолжить приём") : qsTr("Принять")
            onClicked: att.refused(att.files.accept(att.fileId))
        }
        Act {
            shown: att.incoming && !att.accepted && !att.complete
            text: qsTr("Отклонить")
            onClicked: att.refused(att.files.decline(att.fileId))
        }
        Act {
            shown: att.incoming && att.accepted && !att.complete
            text: qsTr("Остановить приём")
            onClicked: att.refused(att.files.pause(att.fileId))
        }
        Act {
            // Запись проигрывается своей кнопкой.
            shown: att.complete && att.kind === ""
            text: qsTr("Открыть")
            onClicked: att.openRequested(att.fileId, att.name)
        }
        Act {
            shown: att.complete
            text: qsTr("Сохранить")
            onClicked: att.saveRequested(att.fileId, att.name)
        }
    }
}
