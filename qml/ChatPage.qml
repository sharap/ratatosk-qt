import QtQuick
import QtQuick.Controls.Material
import QtQuick.Dialogs
import QtQuick.Layouts
import chat.ratatosk.qt

Page {
    id: page

    property alias model: list.model
    property alias view: list
    // Список чатов — выбрать, куда переслать.
    property var chats: null
    property bool showBack: false
    property string avatar: ""
    property bool group: false
    // Можно ли писать: вышедшему из группы переписка остаётся для чтения.
    property bool writable: true
    // Отправка по Ctrl+Enter: Enter тогда переносит строку.
    property bool ctrlEnter: false
    // Канал: почему закрыто поле ввода (ok, left, awaiting, unreadable,
    // noRight), что показывать, пока он не открылся, и чем объяснить тишину.
    property bool channel: false
    property string inputState: "ok"
    property string waitingText: ""
    property bool waitingOffers: false
    property string signalText: ""
    property Channels channels: null
    property ChannelCard channelCard: null
    // Просили ли сказать, когда канал откроется.
    property bool willAnnounce: false
    onOpenChanged: refreshAnnounce()
    onWaitingTextChanged: refreshAnnounce()
    function refreshAnnounce() {
        willAnnounce = channels !== null && open && channels.willAnnounce(model.chatId)
    }
    // Вложения: действия и живой ход передач по идентификатору файла.
    property Files files: null
    // Запись голоса и разбор имён голосовых и видеосообщений.
    property Voice voice: null
    // Плеер и просмотр видео грузятся отдельно: модуля QtMultimedia
    // в системе может не быть.
    readonly property var player: playerLoader.item
    property double recordingSince: 0
    property int recordingSeconds: 0

    function clock(seconds) {
        return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0")
    }
    // Имя для сохранения на диск: человек ищет запись по дате, а система
    // выбирает приложение по расширению. Сырое «12345.voice.ogg» не годится.
    function humanName(name, wallMs) {
        const kind = voice.kindOf(name)
        if (kind === "")
            return name
        const stamp = Qt.formatDateTime(new Date(wallMs), "yyyy-MM-dd HH-mm")
        return kind === "voice" ? qsTr("Голосовое") + " " + stamp + ".ogg"
            : qsTr("Видеосообщение") + " " + stamp + ".mp4"
    }
    function playMedia(fileId, name) {
        const kind = voice.kindOf(name)
        if (kind === "voice" && player === null || kind === "video" && videoLoader.item === null)
            return tell(qsTr("Проигрывать нечем: в системе нет модуля Qt Multimedia"))
        if (kind === "voice" && player.fileId === fileId)
            return player.toggle()
        // Что просили проиграть: файл готовится не сразу (а кружочек
        // на слабом видеоядре ещё и перекодируется), и к тому времени
        // человек мог уйти в другой чат или попросить другое.
        awaitedMedia = fileId
        // Сначала на диск: плеер читает файл, а не базу.
        // OpenGL ES 2 (PinePhone) показывает полосами ролик, чья ширина
        // не кратна 64: такому видеоядру ролик сначала подгоняется.
        const weak = GraphicsInfo.api === GraphicsInfo.OpenGL && GraphicsInfo.majorVersion < 3
        if (kind === "video" && weak)
            tell(qsTr("Готовлю видео к показу…"))
        files.save(fileId, name, kind === "video" && weak ? "video-fit" : kind)
    }
    function startRecording() {
        const refusal = voice.start()
        tell(refusal)
        if (refusal === "") {
            recordingSince = Date.now()
            recordingSeconds = 0
        }
    }

    // Останавливает звук и выгружает плеер с просмотром видео.
    // Запись, которую готовят к проигрыванию; пусто — никакую не ждут.
    property string awaitedMedia: ""

    function releaseMedia() {
        awaitedMedia = ""
        if (voice !== null && voice.recording)
            voice.cancel()
        if (player !== null)
            player.stop()
        if (videoLoader.item !== null)
            videoLoader.item.close()
        if (recorderLoader.item !== null)
            recorderLoader.item.finish(false)
        playerLoader.active = false
        videoLoader.active = false
        recorderLoader.active = false
    }

    Loader {
        id: playerLoader
        source: "Player.qml"
    }
    Loader {
        id: videoLoader
        source: "VideoViewer.qml"
    }
    // Запись кружочка: камера поднимается по просьбе, а не при запуске.
    Loader {
        id: recorderLoader
        active: false
        source: "VideoRecorder.qml"
        onLoaded: item.start(page.voice.videoDraft())
    }
    Connections {
        target: recorderLoader.item
        function onRecorded(path) {
            page.tell(qsTr("Готовлю видеосообщение…"))
            page.voice.finishVideo(path)
        }
        // Пустая причина — человек передумал: черновик стирается молча.
        function onFailed(reason) {
            page.voice.dropVideo(recorderLoader.item.draft)
            page.tell(reason)
        }
        function onClosed() {
            Qt.callLater(() => recorderLoader.active = false)
        }
    }
    // Слабое видеоядро (PinePhone): запись видео ему не по силам.
    readonly property bool weak: GraphicsInfo.api === GraphicsInfo.OpenGL && GraphicsInfo.majorVersion < 3
    function startVideo() {
        if (videoLoader.item === null)
            return tell(qsTr("Записывать нечем: в системе нет модуля Qt Multimedia"))
        recorderLoader.active = true
        if (recorderLoader.item !== null)
            recorderLoader.item.start(voice.videoDraft())
    }
    Connections {
        target: playerLoader.item
        function onFailed(reason) {
            page.tell(reason)
        }
    }
    Connections {
        target: videoLoader.item
        function onFailed(reason) {
            page.tell(reason)
        }
    }
    Timer {
        interval: 500
        repeat: true
        running: page.voice !== null && page.voice.recording
        onTriggered: page.recordingSeconds = Math.floor((Date.now() - page.recordingSince) / 1000)
    }
    Connections {
        target: page.voice
        function onRecorded(path, durationMs, peaks) {
            // Волна — в превью вложения: по ней запись видна до приёма.
            waveform.draw(peaks.split(",").map(Number), preview => {
                page.tell(page.files.send(page.model.chatId, path, preview, ""))
                list.pinned = true
                page.model.refresh()
            })
        }
        function onFailed(reason) {
            page.tell(reason)
        }
        // Кружочек готов: квадрат, имя с длительностью, обложка — в превью.
        function onVideoReady(path, durationMs, cover) {
            page.tell(page.files.send(page.model.chatId, path, cover, ""))
            list.pinned = true
            page.model.refresh()
        }
    }
    property var receivingOf: ({})
    property var sendingOf: ({})
    property var stalledOf: ({})
    property var savingOf: ({})
    // Файлы, приложенные к ещё не отправленному сообщению.
    property var pending: []
    // Что просили сделать с файлом после записи — на случай, когда запись
    // для показа в папке идёт как обычное сохранение.
    property var showInFolder: ({})

    function withEntry(map, key, value) {
        const next = Object.assign({}, map)
        next[key] = value
        return next
    }
    function baseName(path) {
        return decodeURIComponent(String(path).split("/").pop())
    }
    function folderOf(path) {
        return path.substring(0, path.lastIndexOf("/"))
    }
    function attach(urls) {
        let next = pending.slice()
        for (const url of urls) {
            const path = String(url)
            if (next.indexOf(path) >= 0)
                continue
            if (next.length >= files.maxFiles) {
                tell(qsTr("В одном сообщении не больше %1 файлов").arg(files.maxFiles))
                break
            }
            const size = files.sizeOf(path)
            if (size < 0) {
                tell(qsTr("Файл не прочитался: %1").arg(baseName(path)))
                continue
            }
            if (size > files.maxFileBytes) {
                tell(qsTr("Файл слишком велик: %1").arg(baseName(path)))
                continue
            }
            next.push(path)
        }
        pending = next
    }
    // Картинку — своим просмотрщиком, остальное — системным приложением.
    // Исполняемое не открывается никогда: сохраняется и показывается в папке.
    function openFile(fileId, name) {
        if (files.isExecutable(name)) {
            showInFolder = withEntry(showInFolder, fileId, true)
            return files.save(fileId, name, "download")
        }
        files.save(fileId, name, files.isImage(name) ? "view" : "open")
    }
    function saveFile(fileId, name) {
        files.save(fileId, name, "download")
    }

    Connections {
        target: page.files
        function onReceiving(fileId, fraction) {
            page.receivingOf = page.withEntry(page.receivingOf, fileId, fraction)
        }
        function onSending(fileId, fraction) {
            page.sendingOf = page.withEntry(page.sendingOf, fileId, fraction)
            // Пошла — значит больше не стоит.
            if (page.stalledOf[fileId] !== undefined)
                page.stalledOf = page.withEntry(page.stalledOf, fileId, "")
        }
        function onStalled(fileId, reason) {
            page.stalledOf = page.withEntry(page.stalledOf, fileId, reason)
        }
        function onSaving(fileId, fraction) {
            page.savingOf = page.withEntry(page.savingOf, fileId, fraction)
        }
        function onSaved(fileId, path, purpose) {
            page.savingOf = page.withEntry(page.savingOf, fileId, 1)
            // Вид обещает имя, а играть можно только то, что внутри и правда
            // звук или видео: формат проверяется по сигнатуре.
            if (purpose === "voice" || purpose === "video") {
                // Готова, но уже не нужна: молча остаётся в кэше.
                if (page.awaitedMedia !== fileId)
                    return
                page.awaitedMedia = ""
                if (!page.voice.looksLike(path, purpose))
                    return page.tell(qsTr("Это не запись: внутри файла другой формат"))
                if (purpose === "voice")
                    page.player.play(fileId, path)
                else
                    videoLoader.item.show(path)
            } else if (purpose === "view") {
                viewer.fileId = fileId
                viewer.show(page.baseName(path).replace(/^[0-9a-f]+_/, ""), path)
            } else if (purpose === "open") {
                Qt.openUrlExternally("file://" + path)
            } else if (page.showInFolder[fileId]) {
                page.showInFolder = page.withEntry(page.showInFolder, fileId, false)
                Qt.openUrlExternally("file://" + page.folderOf(path))
            } else {
                page.say(qsTr("Сохранено: %1").arg(path))
            }
        }
        function onFailed(fileId, reason) {
            page.savingOf = page.withEntry(page.savingOf, fileId, 1)
            page.tell(reason !== "" ? reason : qsTr("Не удалось сохранить файл"))
        }
    }
    signal back()
    signal titleClicked()
    signal chatRequested(string chatId)

    readonly property bool open: model !== null && model.chatId !== ""
    // Фон переписки: адрес картинки (пусто — без фона) и её плотность.
    readonly property string backdrop: Session.prefsRev >= 0 ? Session.pref("chat_bg", "") : ""
    readonly property real backdropOpacity: Session.prefsRev >= 0
        ? Math.max(0.05, Math.min(1, Number(Session.pref("chat_bg_opacity", "100")) / 100)) : 1

    // На что отвечаем и что правим: одно из двух или ничего.
    property string replyId: ""
    property string replyLine: ""
    property string editId: ""
    // Сообщение, подсвеченное после перехода по цитате.
    property string flashId: ""

    function statusMark(status) {
        switch (status) {
        case "undeliverable": return "!"
        case "pending":
        case "waiting": return "◷"
        case "sent": return "✓"
        case "delivered":
        case "read": return "✓✓"
        default: return ""
        }
    }
    function statusText(status) {
        switch (status) {
        case "undeliverable": return qsTr("Не удалось отправить")
        case "pending": return qsTr("Отправляется")
        case "waiting": return qsTr("Ждёт собеседника") + ". " + Session.waitingNotice
        case "sent": return qsTr("Отправлено")
        case "delivered": return qsTr("Доставлено")
        case "read": return qsTr("Прочитано")
        default: return ""
        }
    }

    function dayStart(ms) {
        const d = new Date(ms)
        return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()
    }
    function dayLabel(ms) {
        const days = Math.round((dayStart(Date.now()) - dayStart(ms)) / 86400000)
        if (days === 0)
            return qsTr("Сегодня")
        if (days === 1)
            return qsTr("Вчера")
        const d = new Date(ms)
        return d.toLocaleDateString(Qt.locale(),
            d.getFullYear() === new Date().getFullYear() ? "d MMMM" : "d MMMM yyyy")
    }
    // Кого цитируют: «\u0001» — меня, пусто — собеседника из заголовка.
    function quoteAuthor(author) {
        return author === "\u0001" ? qsTr("Вы") : author !== "" ? author : page.title
    }

    function tell(refusal) {
        notice.color = Material.color(Material.Red)
        notice.text = refusal
        if (refusal !== "")
            noticeTimer.restart()
    }
    // То же место, но не отказ, а сообщение об исходе.
    function say(text) {
        notice.color = Material.accent
        notice.text = text
        noticeTimer.restart()
    }
    function dropDraft() {
        replyId = ""
        replyLine = ""
        editId = ""
    }
    function submit() {
        const text = input.text
        if (pending.length > 0)
            return previews.make(pending, made => {
                const refusal = files.send(model.chatId, pending.join("\n"), made.join("\n"), text)
                tell(refusal)
                // Своё сообщение с файлом ядро событием не объявляет.
                model.refresh()
                if (refusal === "") {
                    list.pinned = true
                    pending = []
                    dropDraft()
                    input.clear()
                }
            })
        if (text.trim() === "")
            return
        const refusal = editId !== "" ? model.edit(editId, text) : model.send(text, replyId)
        tell(refusal)
        if (refusal === "") {
            if (editId === "")
                list.pinned = true
            dropDraft()
            input.clear()
        }
    }
    function jumpTo(msgId) {
        const row = model.rowOf(msgId)
        if (row < 0)
            return tell(qsTr("Сообщение не нашлось в загруженной истории"))
        list.pinned = false
        list.positionViewAtIndex(row, ListView.Center)
        flashId = msgId
        flashTimer.restart()
    }
    function copy(text) {
        clipboard.text = text
        clipboard.selectAll()
        clipboard.copy()
    }
    function readIfSeen() {
        if (open && visible && list.atYEnd && Qt.application.state === Qt.ApplicationActive)
            model.markRead()
    }

    onVisibleChanged: readIfSeen()
    Connections {
        target: Qt.application
        function onStateChanged() {
            page.readIfSeen()
        }
    }
    Timer { id: flashTimer; interval: 1600; onTriggered: page.flashId = "" }
    Timer { id: noticeTimer; interval: 6000; onTriggered: notice.text = "" }
    TextEdit { id: clipboard; visible: false }

    header: ToolBar {
        visible: page.open

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: page.showBack ? 4 : 16

            ToolButton {
                visible: page.showBack
                text: "←"
                font.pixelSize: 20
                onClicked: page.back()
            }
            // Заголовок ведёт к карточке контакта или к сведениям о группе.
            ItemDelegate {
                Layout.fillWidth: true
                Layout.fillHeight: true
                focusPolicy: Qt.NoFocus
                onClicked: page.titleClicked()

                contentItem: RowLayout {
                    spacing: 10

                    Avatar {
                        size: 34
                    backdrop: Qt.darker(Material.primary, 1.35)
                        source: page.avatar
                        name: page.title
                        group: page.group
                    }
                    Label {
                        Layout.fillWidth: true
                        text: page.title
                        textFormat: Text.PlainText
                        font.pixelSize: 18
                        elide: Text.ElideRight
                    }
                }
            }
        }
    }

    Label {
        anchors.centerIn: parent
        visible: !page.open
        opacity: 0.6
        text: qsTr("Выберите чат")
    }

    // Фон переписки — картинка по выбору человека; сама по себе не ставится.
    Loader {
        anchors.fill: parent
        active: page.open && page.backdrop !== ""

        sourceComponent: Image {
            source: page.backdrop
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            // Не крупнее, чем нужно экрану и чем примет слабое видеоядро.
            sourceSize.width: 2048
            sourceSize.height: 2048
            opacity: page.backdropOpacity
        }
    }

    ListView {
        id: list

        anchors.fill: parent
        anchors.margins: 8
        visible: page.open
        clip: true
        spacing: 4

        // Новое сообщение доводит список до конца, только если человек
        // и так стоял внизу: читающего историю вниз не дёргает.
        property bool pinned: true
        // Чат только что открыт и ещё встаёт на место: в это время верх
        // списка на экране не значит, что человек листает назад.
        property bool settling: true
        // Пока человек листает, список к концу не тянется: высота строк
        // уточняется на ходу, и каждое уточнение иначе дёргало бы его вниз
        // и заставляло строить строки у конца заново.
        onMovementStarted: pinned = false
        onMovementEnded: pinned = atYEnd
        onCountChanged: {
            if (pinned)
                Qt.callLater(positionViewAtEnd)
            Qt.callLater(page.readIfSeen)
        }
        // Высота строк уточняется, когда они нарисованы: список растёт
        // уже после вставки, и конец надо догонять ещё раз.
        onContentHeightChanged: if (pinned) Qt.callLater(positionViewAtEnd)
        onHeightChanged: if (pinned) Qt.callLater(positionViewAtEnd)
        onModelChanged: pinned = true
        onAtYEndChanged: page.readIfSeen()

        // Докрутили до верха — подгрузить более раннее.
        onContentYChanged: {
            if (page.open && !settling && count > 0 && !model.atStart && contentY - originY < 240)
                Qt.callLater(model.loadOlder)
        }
        Timer {
            id: settle
            interval: 400
            onTriggered: list.settling = false
        }

        Connections {
            target: page.model
            // Список перечитан целиком и встаёт заново.
            function onModelReset() {
                list.settling = true
                settle.restart()
                if (list.pinned)
                    Qt.callLater(list.positionViewAtEnd)
            }
            function onChatIdChanged() {
                page.awaitedMedia = ""
                list.pinned = true
                list.settling = true
                settle.restart()
                page.dropDraft()
                page.pending = []
                // Запись и плеер относятся к прежнему чату.
                if (page.voice !== null && page.voice.recording)
                    page.voice.cancel()
                if (page.player !== null)
                    page.player.stop()
                input.clear()
                notice.text = ""
                Qt.callLater(list.positionViewAtEnd)
            }
        }

        ScrollBar.vertical: ScrollBar {
            // Ползунок двигают мышью мимо жестов списка.
            onPressedChanged: if (!pressed) list.pinned = list.atYEnd
        }

        // Касание переписки уводит фокус из поля ввода, а с ним клавиатуру.
        TapHandler {
            acceptedDevices: PointerDevice.TouchScreen
            onTapped: page.forceActiveFocus()
        }

        header: ColumnLayout {
            readonly property bool atStart: page.model !== null && page.model.atStart

            width: ListView.view.width
            height: atStart ? implicitHeight : 0
            visible: atStart
            spacing: 2

            Label {
                Layout.alignment: Qt.AlignHCenter
                Layout.topMargin: 8
                // У канала «начало» — это начало того, что приехало.
                text: page.channel && page.channelCard !== null && page.channelCard.historyEnded
                    ? qsTr("Глубже ничего нет: у спрошенных более ранней истории не нашлось")
                    : qsTr("Начало переписки")
                opacity: 0.5
                font.pixelSize: 12
            }
            // Вступление историю не тянет: иначе подписавшийся оплачивал бы
            // год чужой переписки, которого не просил.
            Button {
                Layout.alignment: Qt.AlignHCenter
                visible: page.channel && page.channelCard !== null && page.channelCard.known
                    && !page.channelCard.historyEnded && page.inputState !== "awaiting"
                enabled: !page.channelCard.pulling
                flat: true
                text: page.channelCard !== null && page.channelCard.pulling
                    ? qsTr("Спрашиваем сидов о более раннем…") : qsTr("Запросить раннее")
                onClicked: page.tell(page.channelCard.pullOlder())
            }
        }

        delegate: Column {
            id: row

            required property string msgId
            required property string body
            required property string html
            required property string htmlOpen
            required property bool mine
            required property string author
            required property bool startsRun
            required property double wallMs
            required property double prevWallMs
            required property string status
            required property bool edited
            required property bool forwarded
            required property string reactions
            required property string replyId
            required property string replyAuthor
            required property string replyText
            required property string files
            required property bool canEdit
            required property string card
            required property string plain
            required property bool outside

            // Спойлер открывается касанием и закрывается, когда строка уходит.
            property bool revealed: false

            width: ListView.view.width
            spacing: 4

            Label {
                width: parent.width
                visible: row.prevWallMs === 0 || page.dayStart(row.prevWallMs) !== page.dayStart(row.wallMs)
                topPadding: 8
                bottomPadding: 4
                horizontalAlignment: Text.AlignHCenter
                text: page.dayLabel(row.wallMs)
                opacity: 0.6
                font.pixelSize: 12
            }

            Item {
                width: parent.width
                height: bubble.height

                Rectangle {
                    id: bubble

                    readonly property int limit: Math.min(row.width * 0.8, 560)

                    anchors.right: row.mine ? parent.right : undefined
                    anchors.left: row.mine ? undefined : parent.left
                    width: Math.min(limit, Math.ceil(column.implicitWidth) + 26)
                    height: column.implicitHeight + 16
                    radius: 14
                    // Цвет тот же, что был у полупрозрачного пузыря на фоне
                    // окна, но сплошной: на картинке сквозь пузырь текст
                    // не прочесть.
                    color: row.mine
                        ? Qt.tint(Material.background, Qt.alpha(Material.accent, 0.25))
                        : Qt.tint(Material.background, Qt.alpha(Material.foreground, 0.08))
                    border.width: page.flashId === row.msgId ? 2 : 0
                    border.color: Material.accent

                    // Касание открывает спойлер; долгое нажатие или правая
                    // кнопка — меню сообщения.
                    TapHandler {
                        acceptedButtons: Qt.LeftButton | Qt.RightButton
                        onLongPressed: menu.offer(bubble, row)
                        onTapped: (point, button) => {
                            if (button === Qt.RightButton)
                                menu.offer(bubble, row)
                            else if (row.htmlOpen !== "")
                                row.revealed = !row.revealed
                        }
                    }

                    ColumnLayout {
                        id: column

                        anchors.fill: parent
                        anchors.margins: 8
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        spacing: 3

                        Label {
                            Layout.fillWidth: true
                            visible: !row.mine && row.author !== "" && row.startsRun
                            text: row.author
                            textFormat: Text.PlainText
                            color: Material.accent
                            font.pixelSize: 12
                            elide: Text.ElideRight
                        }
                        Label {
                            Layout.fillWidth: true
                            visible: row.forwarded
                            text: qsTr("Переслано")
                            font.italic: true
                            font.pixelSize: 12
                            opacity: 0.7
                        }

                        // Цитата: касание ведёт к сообщению, если оно загружено.
                        // Редкие части строки строятся, только когда они
                        // есть: на слабой машине цена строки — это цена
                        // прокрутки.
                        Loader {
                            Layout.fillWidth: true
                            Layout.preferredWidth: item !== null ? item.wanted : 0
                            active: row.replyId !== ""
                            visible: active

                            sourceComponent: Rectangle {
                                readonly property real wanted: Math.max(quoteName.implicitWidth, Math.min(quoteBody.implicitWidth, 260)) + 16

                                implicitHeight: quote.implicitHeight + 8
                                radius: 6
                                color: Qt.alpha(Material.foreground, 0.07)

                                Rectangle {
                                    width: 3
                                    height: parent.height
                                    radius: 2
                                    color: Material.accent
                                }
                                ColumnLayout {
                                    id: quote

                                    anchors.fill: parent
                                    anchors.margins: 4
                                    anchors.leftMargin: 10
                                    spacing: 0

                                    Label {
                                        id: quoteName
                                        Layout.fillWidth: true
                                        visible: row.replyText !== "\u0001"
                                        text: page.quoteAuthor(row.replyAuthor)
                                        textFormat: Text.PlainText
                                        color: Material.accent
                                        font.pixelSize: 12
                                        elide: Text.ElideRight
                                    }
                                    Label {
                                        id: quoteBody
                                        Layout.fillWidth: true
                                        text: row.replyText === "\u0001" ? qsTr("Сообщение недоступно") : row.replyText
                                        textFormat: Text.PlainText
                                        font.pixelSize: 13
                                        font.italic: row.replyText === "\u0001"
                                        opacity: 0.8
                                        elide: Text.ElideRight
                                        maximumLineCount: 1
                                    }
                                }
                                TapHandler {
                                    onTapped: page.jumpTo(row.replyId)
                                }
                            }
                        }

                        // Карточка человека. Проверить её нечем: показываем
                        // отпечаток — единственное, что можно сверить голосом.
                        Loader {
                            Layout.fillWidth: true
                            active: row.card !== ""
                            visible: active

                            sourceComponent: ColumnLayout {
                            spacing: 0

                            Label {
                                Layout.fillWidth: true
                                text: "👤 " + row.card.split("\n")[0]
                                textFormat: Text.PlainText
                                font.pixelSize: 15
                                elide: Text.ElideRight
                            }
                            Label {
                                Layout.fillWidth: true
                                text: row.card.split("\n")[1] || ""
                                textFormat: Text.PlainText
                                font.family: "monospace"
                                font.pixelSize: 11
                                opacity: 0.7
                                wrapMode: Text.WrapAnywhere
                            }
                            // Добавленный так человек остаётся непроверенным:
                            // доверие к приславшему на него не переходит.
                            Label {
                                Layout.fillWidth: true
                                visible: cardAdd.visible
                                text: qsTr("Добавленный так человек остаётся непроверенным: сверить личность можно только при встрече.")
                                wrapMode: Text.Wrap
                                opacity: 0.7
                                font.pixelSize: 11
                            }
                            Label {
                                visible: row.card.split("\n")[3] === "1"
                                text: qsTr("Это вы")
                                opacity: 0.7
                                font.pixelSize: 12
                            }
                            Button {
                                id: cardAdd
                                flat: true
                                visible: row.card.split("\n")[2] === "0" && row.card.split("\n")[3] === "0"
                                text: qsTr("Добавить в контакты")
                                onClicked: page.tell(Session.addSharedContact(row.msgId))
                            }
                            Button {
                                flat: true
                                visible: row.card.split("\n")[2] === "1" && row.card.split("\n")[4] !== ""
                                text: qsTr("Открыть переписку")
                                onClicked: page.chatRequested(row.card.split("\n")[4])
                            }
                            }
                        }

                        Repeater {
                            model: row.files === "" ? [] : row.files.split("\n")

                            delegate: Attachment {
                                required property string modelData

                                Layout.fillWidth: true
                                Layout.minimumWidth: 220
                                fields: modelData.split("\t")
                                files: page.files
                                receivingOf: page.receivingOf
                                sendingOf: page.sendingOf
                                stalledOf: page.stalledOf
                                savingOf: page.savingOf
                                voice: page.voice
                                playingId: page.player !== null ? page.player.fileId : ""
                                playing: page.player !== null && page.player.playing
                                playPosition: page.player !== null ? page.player.position : 0
                                onPlayRequested: (fileId, name) => page.playMedia(fileId, name)
                                onOpenRequested: (fileId, name) => page.openFile(fileId, name)
                                onSaveRequested: (fileId, name) => page.saveFile(fileId, page.humanName(name, row.wallMs))
                                // Принятие и отказ меняют запись о файле,
                                // а события об этом ядро не шлёт.
                                onRefused: reason => {
                                    page.tell(reason)
                                    page.model.refresh()
                                }
                            }
                        }

                        // Разметку пишет наш разбор (см. markup.rs): чужой
                        // HTML в ней экранирован, картинок по ссылке нет.
                        Label {
                            id: content

                            Layout.fillWidth: true
                            visible: row.body !== ""
                            text: row.revealed && row.htmlOpen !== "" ? row.htmlOpen : row.html
                            textFormat: Text.StyledText
                            wrapMode: Text.Wrap
                            font.pixelSize: 15
                            linkColor: Material.accent
                            onLinkActivated: link => linkDialog.ask(link)

                            HoverHandler {
                                cursorShape: content.hoveredLink !== "" ? Qt.PointingHandCursor : Qt.ArrowCursor
                            }
                        }

                        // Слова ядра: не «удалили» и не «подделка».
                        Loader {
                            Layout.fillWidth: true
                            active: row.outside && page.channels !== null
                            visible: active

                            sourceComponent: Label {
                                text: page.channels !== null ? page.channels.notInChannelText : ""
                                textFormat: Text.PlainText
                                wrapMode: Text.Wrap
                                color: Material.color(Material.Orange)
                                font.pixelSize: 11
                            }
                        }

                        Flow {
                            Layout.fillWidth: true
                            visible: row.reactions !== ""
                            spacing: 4

                            Repeater {
                                model: row.reactions === "" ? [] : row.reactions.split("\n")

                                delegate: Rectangle {
                                    id: chip

                                    required property string modelData
                                    readonly property var parts: modelData.split("\t")
                                    readonly property bool own: parts[2] === "1"

                                    width: chipLabel.implicitWidth + 14
                                    height: 24
                                    radius: 12
                                    color: own ? Qt.alpha(Material.accent, 0.35) : Qt.alpha(Material.foreground, 0.1)

                                    Label {
                                        id: chipLabel
                                        anchors.centerIn: parent
                                        text: chip.parts[0] + (chip.parts[1] !== "1" ? " " + chip.parts[1] : "")
                                        textFormat: Text.PlainText
                                        font.pixelSize: 13
                                    }
                                    TapHandler {
                                        onTapped: page.tell(page.model.react(row.msgId, chip.own ? "" : chip.parts[0]))
                                    }
                                }
                            }
                        }

                        Label {
                            id: meta

                            Layout.alignment: Qt.AlignRight
                            text: (row.edited ? qsTr("изменено") + "  " : "")
                                + Qt.formatTime(new Date(row.wallMs), "hh:mm")
                                + (row.mine ? "  " + page.statusMark(row.status) : "")
                            color: row.status === "undeliverable" ? Material.color(Material.Red) : Material.foreground
                            opacity: row.status === "undeliverable" ? 1 : 0.6
                            font.pixelSize: 11

                            HoverHandler { id: metaHover }
                            ToolTip.visible: metaHover.hovered && row.mine && row.status !== ""
                            ToolTip.text: page.statusText(row.status)
                        }
                    }
                }
            }
        }
    }

    DropArea {
        id: drop

        anchors.fill: parent
        enabled: page.open && page.writable
        keys: ["text/uri-list"]
        onDropped: event => {
            if (event.hasUrls)
                page.attach(event.urls.filter(url => String(url).startsWith("file:")))
        }

        Rectangle {
            anchors.fill: parent
            visible: drop.containsDrag
            color: Qt.alpha(Material.background, 0.85)
            border.width: 2
            border.color: Material.accent

            Label {
                anchors.centerIn: parent
                text: qsTr("Отпустите, чтобы прикрепить")
                font.pixelSize: 18
            }
        }
    }

    // Превью картинок перед отправкой: уменьшенная копия во временном
    // файле, по одной за раз. Не картинке превью не делается.
    Item {
        id: previews

        property var paths: []
        property var made: []
        property var done: null
        property int attempt: 0
        // Не уложилась в предел ядра — пробуем мельче.
        readonly property var sides: [320, 200, 128]

        function make(paths, done) {
            previews.paths = paths
            previews.made = []
            previews.done = done
            next()
        }
        function next() {
            if (made.length >= paths.length) {
                loader.source = ""
                return done(made)
            }
            const path = paths[made.length]
            if (!page.files.isImage(page.baseName(path)))
                return push("")
            attempt = 0
            loader.source = ""
            loader.source = path
        }
        function push(preview) {
            made = made.concat([preview])
            Qt.callLater(next)
        }
        function grab() {
            const side = sides[attempt]
            const ratio = Math.min(1, side / Math.max(loader.implicitWidth, loader.implicitHeight))
            const size = Qt.size(Math.max(1, Math.round(loader.implicitWidth * ratio)),
                Math.max(1, Math.round(loader.implicitHeight * ratio)))
            loader.grabToImage(result => {
                const target = Session.tempFile("preview-" + made.length + ".jpg")
                if (!result.saveToFile(target))
                    return push("")
                if (page.files.sizeOf(target) > page.files.maxPreviewBytes && attempt + 1 < sides.length) {
                    attempt++
                    return grab()
                }
                push(target)
            }, size)
        }

        // За краем окна, но в сцене: невидимое снять нельзя.
        x: -10000
        width: loader.width
        height: loader.height

        Image {
            id: loader

            sourceSize.width: 640
            sourceSize.height: 640
            fillMode: Image.PreserveAspectFit
            autoTransform: true
            asynchronous: true
            cache: false
            onStatusChanged: {
                if (source == "")
                    return
                if (status === Image.Ready)
                    previews.grab()
                else if (status === Image.Error)
                    previews.push("")
            }
        }
    }

    // Волна голосового картинкой: белые столбики по прозрачному, как
    // рисует приложение на Compose, — чтобы оба клиента красили её одинаково.
    Item {
        id: waveform

        property var peaks: []
        property var done: null

        function draw(peaks, done) {
            waveform.peaks = peaks
            waveform.done = done
            canvas.requestPaint()
        }

        // За краем окна, но в сцене: невидимое снять нельзя.
        x: -10000
        y: 400
        width: 240
        height: 48

        Canvas {
            id: canvas

            anchors.fill: parent
            onPaint: {
                const ctx = getContext("2d")
                ctx.clearRect(0, 0, width, height)
                const bars = 48
                const step = width / bars
                ctx.strokeStyle = "white"
                ctx.lineWidth = 3
                ctx.lineCap = "round"
                for (let bar = 0; bar < bars; bar++) {
                    const level = waveform.peaks.length > 0
                        ? waveform.peaks[Math.min(waveform.peaks.length - 1, Math.floor(bar * waveform.peaks.length / bars))] : 0
                    const tall = (height - 6) * Math.max(0.05, Math.min(1, level))
                    const x = step * bar + step / 2
                    ctx.beginPath()
                    ctx.moveTo(x, (height - tall) / 2)
                    ctx.lineTo(x, (height + tall) / 2)
                    ctx.stroke()
                }
            }
            onPainted: {
                if (waveform.done === null)
                    return
                const done = waveform.done
                waveform.done = null
                canvas.grabToImage(result => {
                    const target = Session.tempFile("wave.png")
                    done(result.saveToFile(target) ? target : "")
                })
            }
        }
    }

    MediaViewer {
        id: viewer

        property string fileId: ""
        onSaveRequested: page.saveFile(fileId, name)
    }

    FileDialog {
        id: attachDialog

        title: qsTr("Прикрепить файлы")
        fileMode: FileDialog.OpenFiles
        onAccepted: page.attach(selectedFiles)
    }

    RoundButton {
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 12
        visible: page.open && !list.atYEnd && list.count > 0
        text: "↓"
        font.pixelSize: 18
        ToolTip.visible: hovered
        ToolTip.text: qsTr("К последним сообщениям")
        onClicked: {
            list.pinned = true
            list.positionViewAtEnd()
        }
    }

    // --- Меню сообщения ------------------------------------------------------

    // Не Menu: меню забирает фокус у поля ввода, а с ним уходит клавиатура.
    Popup {
        id: menu

        property var row: null

        function offer(bubble, row) {
            menu.row = row
            const at = bubble.mapToItem(page, 0, 0)
            x = Math.max(0, Math.min(at.x, page.width - width))
            y = Math.max(0, Math.min(at.y, page.height - height))
            open()
        }
        function act(what) {
            close()
            what()
        }

        padding: 4
        margins: 8
        focus: false

        component Entry: ItemDelegate {
            Layout.fillWidth: true
            focusPolicy: Qt.NoFocus
            height: 40
        }

        contentItem: ColumnLayout {
            spacing: 0

            Row {
                Layout.alignment: Qt.AlignHCenter

                Repeater {
                    model: ["👍", "❤️", "😂", "😮", "😢", "🙏"]

                    delegate: ToolButton {
                        required property string modelData
                        text: modelData
                        font.pixelSize: 20
                        focusPolicy: Qt.NoFocus
                        onClicked: menu.act(() => page.tell(page.model.react(menu.row.msgId, modelData)))
                    }
                }
            }
            Entry {
                text: qsTr("Ответить")
                onClicked: menu.act(() => {
                    page.editId = ""
                    page.replyId = menu.row.msgId
                    page.replyLine = menu.row.plain
                    input.forceActiveFocus()
                })
            }
            Entry {
                visible: menu.row !== null && menu.row.body !== ""
                text: qsTr("Копировать текст")
                onClicked: menu.act(() => page.copy(menu.row.body))
            }
            Entry {
                visible: menu.row !== null && menu.row.canEdit
                text: qsTr("Изменить")
                onClicked: menu.act(() => {
                    page.replyId = ""
                    page.editId = menu.row.msgId
                    input.text = menu.row.body
                    input.forceActiveFocus()
                    input.cursorPosition = input.length
                })
            }
            Entry {
                text: qsTr("Переслать")
                onClicked: menu.act(() => {
                    forwardDialog.msgId = menu.row.msgId
                    forwardDialog.open()
                })
            }
            Entry {
                visible: menu.row !== null && menu.row.mine && menu.row.status === "undeliverable"
                    && menu.row.body !== "" && menu.row.files === ""
                text: qsTr("Отправить ещё раз")
                onClicked: menu.act(() => page.tell(page.model.resend(menu.row.msgId)))
            }
            Entry {
                text: qsTr("Удалить у себя")
                onClicked: menu.act(() => removal.ask(menu.row.msgId, false))
            }
            Entry {
                visible: menu.row !== null && menu.row.mine
                text: qsTr("Удалить у всех")
                Material.foreground: Material.Red
                onClicked: menu.act(() => removal.ask(menu.row.msgId, true))
            }
        }
    }

    // --- Диалоги -------------------------------------------------------------

    Dialog {
        id: removal

        property string msgId: ""
        property bool forAll: false

        function ask(msgId, forAll) {
            removal.msgId = msgId
            removal.forAll = forAll
            open()
        }

        parent: Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: forAll ? qsTr("Удалить у всех?") : qsTr("Удалить у себя?")
        onAccepted: page.tell(page.model.remove(msgId, forAll))

        ColumnLayout {
            anchors.fill: parent

            // Слова ядра: «удалить у всех» — просьба, а не обещание.
            Label {
                Layout.fillWidth: true
                text: removal.forAll ? Session.retractionNotice : Session.deletionNotice
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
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
                text: removal.forAll ? qsTr("Удалить у всех") : qsTr("Удалить у себя")
                Material.foreground: Material.Red
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    Dialog {
        id: forwardDialog

        property string msgId: ""

        parent: Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        height: Math.min(parent.height - 64, 520)
        modal: true
        title: qsTr("Переслать в...")
        standardButtons: Dialog.Cancel

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: Session.forwardNotice
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: 0.7
                font.pixelSize: 12
            }
            ListView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                model: page.chats

                delegate: ItemDelegate {
                    required property string chatId
                    required property string title

                    width: ListView.view.width
                    text: title
                    onClicked: {
                        page.tell(page.model.forward(forwardDialog.msgId, chatId))
                        forwardDialog.close()
                    }
                }
            }
        }
    }

    // Ссылку открываем, только показав, куда она ведёт: подпись в сообщении
    // выбирает собеседник, и она может говорить одно, а адрес — другое.
    Dialog {
        id: linkDialog

        property string link: ""

        function ask(link) {
            linkDialog.link = link
            open()
        }

        parent: Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 460)
        modal: true
        title: qsTr("Открыть ссылку?")
        onAccepted: Qt.openUrlExternally(link)

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: linkDialog.link
                textFormat: Text.PlainText
                font.family: "monospace"
                wrapMode: Text.WrapAnywhere
            }
        }

        footer: DialogButtons {
            Button {
                flat: true
                text: qsTr("Открыть")
                onClicked: linkDialog.accept()
            }
            Button {
                flat: true
                text: qsTr("Отмена")
                onClicked: linkDialog.reject()
            }
            Button {
                flat: true
                text: qsTr("Копировать")
                onClicked: {
                    page.copy(linkDialog.link)
                    linkDialog.close()
                }
            }
        }
    }

    // --- Поле ввода ----------------------------------------------------------

    footer: ToolBar {
        visible: page.open
        Material.background: Material.backgroundColor

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            Label {
                id: notice

                Layout.fillWidth: true
                Layout.leftMargin: 12
                Layout.rightMargin: 12
                visible: text !== ""
                wrapMode: Text.Wrap
            }

            // Что сейчас делает поле: отвечает или правит.
            RowLayout {
                Layout.fillWidth: true
                Layout.leftMargin: 12
                visible: page.replyId !== "" || page.editId !== ""
                spacing: 8

                Rectangle {
                    Layout.preferredWidth: 3
                    Layout.fillHeight: true
                    radius: 2
                    color: Material.accent
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    Label {
                        Layout.fillWidth: true
                        text: page.editId !== "" ? qsTr("Правка сообщения") : qsTr("Ответ: %1").arg(page.replyLine)
                        textFormat: Text.PlainText
                        color: Material.accent
                        font.pixelSize: 13
                        elide: Text.ElideRight
                    }
                    // Слова ядра: прежний текст собеседник мог уже прочитать.
                    Label {
                        Layout.fillWidth: true
                        visible: page.editId !== ""
                        text: Session.editNotice
                        textFormat: Text.PlainText
                        wrapMode: Text.Wrap
                        opacity: 0.7
                        font.pixelSize: 11
                    }
                }
                ToolButton {
                    text: "✕"
                    focusPolicy: Qt.NoFocus
                    onClicked: {
                        if (page.editId !== "")
                            input.clear()
                        page.dropDraft()
                    }
                }
            }

            // Приложенное к ещё не отправленному сообщению.
            Flow {
                Layout.fillWidth: true
                Layout.leftMargin: 12
                Layout.rightMargin: 12
                visible: page.pending.length > 0
                spacing: 6

                Repeater {
                    model: page.pending

                    delegate: Rectangle {
                        id: chip

                        required property string modelData
                        required property int index
                        readonly property bool picture: page.files.isImage(page.baseName(modelData))
                        // Сколько места имени: плашка не шире строки ввода.
                        readonly property real room: Math.min(260, chip.parent.width)
                            - (picture ? 44 : 12) - 30

                        width: (picture ? 44 : 12) + chipName.width + 30
                        height: picture ? 44 : 30
                        radius: picture ? 8 : 15
                        color: Qt.alpha(Material.foreground, 0.1)

                        // Миниатюра: что именно уйдёт, видно до отправки.
                        // Декодируется сразу мелкой — снимок бывает огромным.
                        Loader {
                            x: 4
                            y: 4
                            width: 36
                            height: 36
                            active: chip.picture

                            sourceComponent: Image {
                                source: chip.modelData
                                sourceSize.width: 108
                                sourceSize.height: 108
                                fillMode: Image.PreserveAspectCrop
                                asynchronous: true
                                autoTransform: true
                                clip: true
                            }
                        }
                        Label {
                            id: chipName

                            x: chip.picture ? 44 : 12
                            anchors.verticalCenter: parent.verticalCenter
                            // Имя не длиннее отведённого: лишнее — многоточием.
                            width: Math.min(implicitWidth, Math.max(40, chip.room))
                            text: page.baseName(chip.modelData)
                            textFormat: Text.PlainText
                            font.pixelSize: 13
                            elide: Text.ElideMiddle
                        }
                        ToolButton {
                            anchors.right: parent.right
                            anchors.rightMargin: 2
                            anchors.verticalCenter: parent.verticalCenter
                            width: 26
                            height: 26
                            padding: 0
                            text: "✕"
                            font.pixelSize: 11
                            focusPolicy: Qt.NoFocus
                            onClicked: page.pending = page.pending.filter((path, at) => at !== chip.index)
                        }
                    }
                }
            }

            // Чем объяснить тишину в канале — слова ядра.
            Label {
                Layout.fillWidth: true
                Layout.leftMargin: 12
                Layout.rightMargin: 12
                Layout.topMargin: 6
                visible: page.channel && page.signalText !== ""
                text: page.signalText
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                color: Material.color(Material.Orange)
                font.pixelSize: 12
            }
            // Канал ещё не открылся: что происходит и можно ли не ждать у окна.
            RowLayout {
                Layout.fillWidth: true
                Layout.leftMargin: 12
                Layout.rightMargin: 8
                visible: page.channel && page.waitingText !== ""
                spacing: 8

                Label {
                    Layout.fillWidth: true
                    text: page.waitingText
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    font.pixelSize: 13
                }
                Button {
                    flat: true
                    visible: page.waitingOffers
                    enabled: !page.willAnnounce
                    focusPolicy: Qt.NoFocus
                    text: page.willAnnounce ? qsTr("Сообщим, когда откроется") : qsTr("Сообщить, когда откроется")
                    onClicked: {
                        page.channels.announceWhenOpen(page.model.chatId, true)
                        page.refreshAnnounce()
                    }
                }
            }
            Label {
                Layout.fillWidth: true
                Layout.margins: 12
                visible: !page.writable && page.waitingText === ""
                text: page.inputState === "left" && page.channel ? qsTr("Вы больше не читаете этот канал")
                    : page.inputState === "left" ? qsTr("Вы вышли из группы. Переписка осталась только для чтения.")
                    : page.inputState === "noRight" ? qsTr("Права писать в этом канале нет")
                    : page.inputState === "awaiting" ? qsTr("Заявка отправлена: ждём, пока владелец впустит")
                    : qsTr("Читать пока нечем: ключ чтения ещё не приехал")
                wrapMode: Text.Wrap
                opacity: 0.7
            }
            // Идёт запись голоса: вместо поля — время и два исхода.
            RowLayout {
                Layout.fillWidth: true
                Layout.leftMargin: 16
                Layout.rightMargin: 8
                visible: page.writable && page.voice !== null && page.voice.recording
                spacing: 8

                Label {
                    text: "●"
                    color: Material.color(Material.Red)
                }
                Label {
                    Layout.fillWidth: true
                    text: qsTr("Запись… %1").arg(page.clock(page.recordingSeconds))
                }
                Button {
                    flat: true
                    focusPolicy: Qt.NoFocus
                    text: qsTr("Не отправлять")
                    onClicked: page.voice.cancel()
                }
                Button {
                    highlighted: true
                    focusPolicy: Qt.NoFocus
                    text: qsTr("Отправить")
                    onClicked: page.voice.stop()
                }
            }
            RowLayout {
                Layout.fillWidth: true
                Layout.leftMargin: 8
                Layout.rightMargin: 4
                visible: page.writable && !(page.voice !== null && page.voice.recording)

                ToolButton {
                    text: "📎"
                    font.pixelSize: 18
                    focusPolicy: Qt.NoFocus
                    // Правка меняет текст, а не вложения.
                    enabled: page.editId === ""
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Прикрепить файлы")
                    onClicked: attachDialog.open()
                }
                TextArea {
                    id: input

                    Layout.fillWidth: true
                    placeholderText: page.ctrlEnter
                        ? qsTr("Сообщение (Ctrl+Enter — отправить)")
                        : qsTr("Сообщение")
                    wrapMode: TextEdit.Wrap
                    selectByMouse: true
                    persistentSelection: true

                    TextTools { edit: input }

                    // Enter отправляет, Shift+Enter переносит строку (или
                    // наоборот — Ctrl+Enter, если так выбрано в настройках);
                    // Esc бросает ответ или правку.
                    Keys.onPressed: event => {
                        const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter
                        const sends = page.ctrlEnter
                            ? (event.modifiers & Qt.ControlModifier)
                            : !(event.modifiers & Qt.ShiftModifier)
                        if (enter && sends) {
                            event.accepted = true
                            page.submit()
                        } else if (event.key === Qt.Key_Escape && (page.replyId !== "" || page.editId !== "")) {
                            event.accepted = true
                            if (page.editId !== "")
                                input.clear()
                            page.dropDraft()
                        }
                    }
                }
                // Пока писать нечего, на месте отправки — запись: кружочек
                // (там, где его потянет машина) и голос.
                ToolButton {
                    visible: page.voice !== null && page.voice.available && page.editId === ""
                        && input.text.trim() === "" && page.pending.length === 0
                        && !page.weak && videoLoader.item !== null
                    text: "🎥"
                    font.pixelSize: 18
                    focusPolicy: Qt.NoFocus
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Записать видеосообщение")
                    onClicked: page.startVideo()
                }
                ToolButton {
                    visible: page.voice !== null && page.voice.available && page.editId === ""
                        && input.text.trim() === "" && page.pending.length === 0
                    text: "🎤"
                    font.pixelSize: 18
                    focusPolicy: Qt.NoFocus
                    ToolTip.visible: hovered
                    ToolTip.text: qsTr("Записать голосовое")
                    onClicked: page.startRecording()
                }
                ToolButton {
                    visible: !(page.voice !== null && page.voice.available && page.editId === ""
                        && input.text.trim() === "" && page.pending.length === 0)
                    text: page.editId !== "" ? "✓" : "➤"
                    font.pixelSize: 20
                    focusPolicy: Qt.NoFocus
                    enabled: input.text.trim() !== "" || page.pending.length > 0
                    onClicked: page.submit()
                }
            }
        }
    }
}
