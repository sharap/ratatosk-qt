import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

ApplicationWindow {
    id: root

    width: Session.shotWidth > 0 ? Session.shotWidth : 960
    height: 640
    visible: true

    Material.theme: Material.System
    Material.accent: themeColor
    // Заголовки окон красит основной цвет темы, а не акцент.
    Material.primary: themeColor

    // Цвет темы: выбор человека из настроек, а без него — бирюзовый.
    readonly property var themeColors: [
        { name: "", color: Material.color(Material.Teal) },
        { name: "red", color: Material.color(Material.Red) },
        { name: "pink", color: Material.color(Material.Pink) },
        { name: "purple", color: Material.color(Material.DeepPurple) },
        { name: "indigo", color: Material.color(Material.Indigo) },
        { name: "blue", color: Material.color(Material.Blue) },
        { name: "cyan", color: Material.color(Material.Cyan) },
        { name: "green", color: Material.color(Material.Green) },
        { name: "orange", color: Material.color(Material.DeepOrange) },
        { name: "brown", color: Material.color(Material.Brown) },
        { name: "grey", color: Material.color(Material.BlueGrey) }
    ]
    readonly property color themeColor: {
        // Счётчик читается явно: по нему привязка узнаёт о новой записи.
        const chosen = Session.prefsRev < 0 ? "" : Session.pref("theme_color", "")
        const found = themeColors.find(entry => entry.name === chosen)
        return found !== undefined ? found.color : themeColors[0].color
    }
    readonly property bool ctrlEnter: Session.prefsRev >= 0 && Session.pref("send_ctrl_enter", "0") === "1"

    // Широкое окно показывает список и открытое рядом, узкое — что-то одно.
    readonly property bool wide: width >= 720

    // Раздел слева и стопка открытого справа: верх стопки виден, «назад»
    // снимает его. Раскладка рисуется прямо по этому состоянию.
    property string section: "chats"
    property var stack: []
    readonly property var top: stack.length > 0 ? stack[stack.length - 1] : null
    readonly property string topKind: top !== null ? top.kind : ""
    readonly property bool chatOpen: topKind === "chat"
    // Открытый чат так, как он числится в списке: имя, лицо, группа ли.
    property var openChat: ({ title: "", avatar: "", group: false, joined: true, kind: "contact",
        inputState: "ok", waiting: "", waitingOffers: false, signal: "" })

    function chatRow(chatId) {
        const count = chats.rowCount(chats.index(-1, -1))
        for (let at = 0; at < count; at++) {
            const index = chats.index(at, 0)
            if (chats.data(index, Qt.UserRole) === chatId)
                return {
                    title: chats.data(index, Qt.UserRole + 1),
                    group: chats.data(index, Qt.UserRole + 4),
                    avatar: chats.data(index, Qt.UserRole + 6),
                    joined: chats.data(index, Qt.UserRole + 7),
                    kind: chats.data(index, Qt.UserRole + 8),
                    inputState: chats.data(index, Qt.UserRole + 9),
                    waiting: chats.data(index, Qt.UserRole + 10),
                    waitingOffers: chats.data(index, Qt.UserRole + 11),
                    signal: chats.data(index, Qt.UserRole + 12)
                }
        }
        return null
    }
    function refreshOpenChat() {
        const row = messages.chatId !== "" ? chatRow(messages.chatId) : null
        if (row !== null)
            openChat = row
    }
    function show(newStack) {
        stack = newStack
        const chat = newStack.find(pane => pane.kind === "chat")
        const wanted = chat !== undefined ? chat.chatId : ""
        if (messages.chatId !== wanted)
            messages.open(wanted)
        refreshOpenChat()
        if (topKind === "contact")
            contactCard.load(top.chatId)
        if (topKind === "group")
            groupCard.load(top.chatId)
        // Запрос ранней истории канала идёт через его карточку; открытая
        // справа страница канала важнее и грузится последней.
        if (wanted !== "" && openChat.kind === "channel")
            channelCard.load(wanted)
        if (topKind === "channel")
            channelCard.load(top.chatId)
    }
    // Чат — с чистого листа: слева «Чаты», справа только он.
    function openChatPane(chatId) {
        section = "chats"
        show([{ kind: "chat", chatId: chatId }])
    }
    // Карточка контакта: из списка контактов — с чистого листа, из чата —
    // поверх него.
    function openContact(chatId, fromChat) {
        if (fromChat)
            return show(stack.concat([{ kind: "contact", chatId: chatId }]))
        section = "contacts"
        show([{ kind: "contact", chatId: chatId }])
    }
    function openGroup(chatId) {
        show(stack.concat([{ kind: "group", chatId: chatId }]))
    }
    function openChannel(chatId) {
        show(stack.concat([{ kind: "channel", chatId: chatId }]))
    }
    function openProfile() {
        show([{ kind: "profile" }])
    }
    // Настройки и профиль заменяют правую часть, список слева не трогают.
    function openSettings() {
        show([{ kind: "settings" }])
    }
    function back() {
        show(stack.slice(0, -1))
    }

    // Отказ ядра и его обязательные тексты — полоской внизу окна.
    function toast(text) {
        toastLabel.text = text
        toastBar.open()
    }

    // Экранная клавиатура идёт за фокусом: есть поле для ввода — показана,
    // фокус ушёл — спрятана.
    function keyboard(visible) {
        Session.keyboard(visible)
    }
    onActiveFocusItemChanged: {
        const item = activeFocusItem
        keyboard((item instanceof TextInput || item instanceof TextEdit) && !item.readOnly)
    }

    // Экран входа: создание, если аккаунтов нет или попросили новый;
    // выбранный аккаунт — его открытие; иначе список.
    property bool creating: false
    property int accountCount: accounts.rowCount(accounts.index(-1, -1))
    readonly property string entry: Session.ready ? ""
        : (creating || accountCount === 0) && Session.selectedId === "" ? "create"
        : Session.selectedId !== "" ? "unlock"
        : "accounts"

    // Плеер и запись голоса уходят раньше окна: звуковой сервер, брошенный
    // на полуслове при выходе, роняет приложение уже после закрытия.
    Connections {
        target: Qt.application
        function onAboutToQuit() {
            chatPage.releaseMedia()
        }
    }
    // Есть значок в трее — крестик прячет окно, а не закрывает приложение:
    // иначе сообщения перестали бы приходить. Нет значка (телефон) —
    // закрытие есть закрытие, вернуть спрятанное окно было бы нечем.
    readonly property bool trayReady: trayLoader.item !== null && trayLoader.item.available
    onClosing: close => {
        if (trayReady && Session.shotPath === "" && !Session.bench) {
            close.accepted = false
            hide()
        } else {
            chatPage.releaseMedia()
        }
    }
    function bringUp() {
        // Не `show()`: так в этом окне зовётся смена стопки справа.
        visible = true
        raise()
        requestActivate()
    }

    // --- Сканер QR ------------------------------------------------------------
    // Грузится по первой просьбе, а не при запуске: вместе с ним
    // поднимается Qt Multimedia. Есть ли модуль вообще, узнаём сразу —
    // пустой пробой, — чтобы не показывать кнопку, которая не сработает.
    //
    // Камера есть, когда собрано с Qt Multimedia **и** он видит хотя бы
    // одну: на PinePhone сегодня не видит ни одной, и кнопок камеры там
    // нет — появятся сами, если это починят в системе.
    readonly property bool hasCamera: scanProbe.status === Loader.Ready && scanProbe.item.cameras > 0
    readonly property bool canScan: hasCamera
    property var scanDone: null

    // Код с картинки: снимок или скриншот выбирает человек.
    function scanFile(done) {
        scanDone = done
        scanFileLoader.active = true
        scanFileLoader.item.open()
    }
    Scanner { id: fileReader }
    Loader {
        id: scanFileLoader

        active: false
        source: "QrFilePicker.qml"
    }
    Connections {
        target: scanFileLoader.item
        function onAccepted() {
            const file = scanFileLoader.item.selectedFile.toString()
            const text = fileReader.decodeFile(file)
            if (text === "")
                root.toast(fileReader.fileTrouble(file))
            else if (root.scanDone !== null)
                root.scanDone(text)
            root.scanDone = null
        }
    }

    function scanQr(done) {
        scanDone = done
        scanLoader.active = true
        if (scanLoader.item !== null)
            scanLoader.item.start()
    }
    Loader {
        id: scanProbe

        source: "QrScannerProbe.qml"
    }
    Loader {
        id: scanLoader

        active: false
        source: "QrScanner.qml"
        onLoaded: item.start()
    }
    Connections {
        target: scanLoader.item
        function onScanned(text) {
            if (root.scanDone !== null)
                root.scanDone(text)
            root.scanDone = null
        }
        // Закрыт — выгружаем: живая камера при выходе роняла бы
        // приложение так же, как живой плеер.
        function onClosed() {
            Qt.callLater(() => scanLoader.active = false)
        }
    }

    Loader {
        id: trayLoader

        source: "Tray.qml"
        onLoaded: {
            item.windowVisible = Qt.binding(() => root.visible)
            item.unread = Qt.binding(() => root.unreadTotal)
        }
    }
    Connections {
        target: trayLoader.item
        function onToggleRequested() {
            if (root.visible && root.active)
                root.hide()
            else
                root.bringUp()
        }
        function onQuitRequested() {
            Qt.quit()
        }
    }

    // --- Уведомления ---------------------------------------------------------

    Notifier {
        id: notifier
        onOpened: chatId => {
            root.bringUp()
            if (Session.ready && chatId !== "")
                root.openChatPane(chatId)
        }
    }
    property int unreadTotal: 0
    function countUnread() {
        let total = 0
        const count = chats.rowCount(chats.index(-1, -1))
        for (let at = 0; at < count; at++)
            total += chats.data(chats.index(at, 0), Qt.UserRole + 5)
        unreadTotal = total
    }
    title: unreadTotal > 0 ? "(" + unreadTotal + ") Ratatosk" : "Ratatosk"

    AccountListModel {
        id: accounts
        onModelReset: root.accountCount = rowCount(index(-1, -1))
    }
    Connections {
        target: Session
        function onAccountsChanged() {
            accounts.refresh()
        }
        function onReadyChanged() {
            // Уведомления одного аккаунта другому не показываются.
            if (!Session.ready)
                notifier.dismissAll()
            root.creating = false
            root.section = "chats"
            root.show([])
            chats.refresh()
            contacts.refresh()
            transports.refresh()
            files.refresh()
            pairing.refresh()
            if (Session.ready)
                root.rehearse()
        }
        function onRefused(reason) {
            root.toast(reason)
        }
        function onTold(text) {
            root.toast(text)
        }
    }

    ChatListModel {
        id: chats
        onModelReset: {
            root.refreshOpenChat()
            root.countUnread()
        }
        onAnnounce: (key, chatId, title, body) => notifier.show(key, chatId, title, body)
    }
    ContactListModel { id: contacts }
    Transports { id: transports }
    Files { id: files }
    Voice { id: voice }
    Pairing { id: pairing }
    Mesh { id: mesh }
    Nostr { id: nostr }
    ContactCard { id: contactCard }
    ChannelCard { id: channelCard }
    Channels { id: channels }
    GroupCard { id: groupCard }
    // Непрочитанное не копится в чате, который человек сейчас видит.
    readonly property string seenChat: Qt.application.state === Qt.ApplicationActive
        && chatOpen ? messages.chatId : ""
    onSeenChatChanged: {
        chats.setActive(seenChat)
        // Человек открыл этот чат — уведомления о нём больше не нужны.
        if (seenChat !== "") {
            notifier.dismiss("chat:" + seenChat)
            notifier.dismiss("reaction:" + seenChat)
        }
    }
    MessageListModel { id: messages }

    // Проверка без экрана: открыть первый чат, снять окно в файл, выйти.
    Timer {
        interval: 1500
        repeat: true
        running: Session.shotPath !== ""
        onTriggered: {
            const target = root.entry === "create" ? createPage
                : root.entry === "unlock" ? unlockPage
                : root.entry === "accounts" ? accountsPage : panes
            // На настоящем экране окно может ещё не получить размер:
            // тогда снимать нечего, ждём следующего раза.
            if (target.width < 1 || target.height < 1)
                return
            stop()
            target.grabToImage(result => {
                result.saveToFile(Session.shotPath)
                Qt.quit()
            })
        }
    }
    // Замер плавности: прокрутка чата к началу и обратно, время каждого кадра.
    FrameAnimation {
        id: frames

        property var times: []
        onTriggered: times.push(frameTime * 1000)
    }
    SequentialAnimation {
        id: sweep

        PauseAnimation { duration: 2000 }
        // Как при настоящей прокрутке пальцем: список к концу не тянется.
        ScriptAction { script: { chatPage.view.pinned = false; frames.times = []; frames.start() } }
        NumberAnimation {
            target: chatPage.view; property: "contentY"
            to: chatPage.view.originY; duration: Session.benchMs
        }
        NumberAnimation {
            target: chatPage.view; property: "contentY"
            to: chatPage.view.originY + chatPage.view.contentHeight - chatPage.view.height
            duration: Session.benchMs
        }
        ScriptAction {
            script: {
                frames.stop()
                const t = frames.times.slice(1).sort((a, b) => a - b)
                const sum = t.reduce((a, b) => a + b, 0)
                const at = share => t[Math.min(t.length - 1, Math.floor(t.length * share))].toFixed(1)
                Session.report("прокрутка: кадров " + t.length
                    + ", в среднем " + (sum / t.length).toFixed(1) + " мс (" + (1000 * t.length / sum).toFixed(0) + " к/с)"
                    + ", медиана " + at(0.5) + ", 95% " + at(0.95) + ", худший " + at(1) + " мс"
                    + "; проход " + Session.benchMs + " мс"
                    + "; строк " + chatPage.view.count + ", окно " + root.width + "×" + root.height)
                Qt.quit()
            }
        }
    }

    // Проверка без экрана и замер: открыть первый чат, как только аккаунт
    // открылся.
    function rehearse() {
        if (Session.bench)
            sweep.start()
        if ((Session.shotPath === "" && !Session.bench) || chats.rowCount(chats.index(-1, -1)) === 0)
            return
        root.openChatPane(chats.data(chats.index(0, 0), Qt.UserRole))
        if (Session.shotSay !== "")
            messages.send(Session.shotSay, "")
    }

    OnboardingPage {
        id: createPage
        anchors.fill: parent
        visible: root.entry === "create"
        canCancel: root.accountCount > 0
        onCancelled: root.creating = false
        onRestoreRequested: backupFlow.startRestore()
        onCompanionRequested: companionDialog.open()
    }
    UnlockPage {
        id: unlockPage
        anchors.fill: parent
        visible: root.entry === "unlock"
    }
    AccountsPage {
        id: accountsPage
        anchors.fill: parent
        visible: root.entry === "accounts"
        model: accounts
        onCreateRequested: root.creating = true
        onRestoreRequested: backupFlow.startRestore()
        onCompanionRequested: companionDialog.open()
    }

    RowLayout {
        id: panes

        anchors.fill: parent
        spacing: 0
        visible: Session.ready

        // --- Слева: список чатов или контактов и переключатель между ними.
        ColumnLayout {
            Layout.fillHeight: true
            Layout.fillWidth: !root.wide
            Layout.preferredWidth: 320
            Layout.maximumWidth: root.wide ? 320 : -1
            visible: root.wide || root.stack.length === 0
            spacing: 0

            ChatListPage {
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: root.section === "chats"

                model: chats
                currentChatId: root.chatOpen ? messages.chatId : ""
                onChatPicked: chatId => root.openChatPane(chatId)
                onProfileRequested: root.openProfile()
                onSettingsRequested: root.openSettings()
                onAddContactRequested: addContact.open()
                onCreateGroupRequested: createGroup.open()
                onCreateChannelRequested: channelDialogs.startCreate()
                onSubscribeRequested: channelDialogs.startSubscribe()
            }
            ContactsPage {
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: root.section === "contacts"

                model: contacts
                currentChatId: root.topKind === "contact" ? root.top.chatId : ""
                onContactPicked: chatId => root.openContact(chatId, false)
                onAddRequested: addContact.open()
            }
            TabBar {
                Layout.fillWidth: true
                position: TabBar.Footer
                currentIndex: root.section === "contacts" ? 1 : 0

                TabButton {
                    text: qsTr("Чаты")
                    onClicked: root.section = "chats"
                }
                TabButton {
                    text: qsTr("Контакты")
                    onClicked: root.section = "contacts"
                }
            }
        }

        Rectangle {
            Layout.fillHeight: true
            Layout.preferredWidth: 1
            visible: root.wide
            color: Material.dividerColor
        }

        // --- Справа: верх стопки.
        Item {
            Layout.fillHeight: true
            Layout.fillWidth: true
            visible: root.wide || root.stack.length > 0

            ChatPage {
                id: chatPage

                anchors.fill: parent
                visible: root.chatOpen || root.stack.length === 0

                model: messages
                chats: chats
                title: root.openChat.title
                avatar: root.openChat.avatar
                group: root.openChat.group
                writable: root.openChat.joined && root.openChat.inputState === "ok"
                channel: root.openChat.kind === "channel"
                inputState: root.openChat.joined ? root.openChat.inputState : "left"
                waitingText: root.openChat.waiting
                waitingOffers: root.openChat.waitingOffers
                signalText: root.openChat.signal
                channels: channels
                channelCard: channelCard
                ctrlEnter: root.ctrlEnter
                files: files
                voice: voice
                showBack: !root.wide
                onBack: root.back()
                onTitleClicked: root.openChat.kind === "channel" ? root.openChannel(messages.chatId)
                    : root.openChat.group ? root.openGroup(messages.chatId)
                    : root.openContact(messages.chatId, true)
                onChatRequested: chatId => root.openChatPane(chatId)
            }
            ContactPage {
                anchors.fill: parent
                visible: root.topKind === "contact"

                card: contactCard
                chats: chats
                showBack: !root.wide || root.stack.length > 1
                onBack: root.back()
                onChatRequested: chatId => root.openChatPane(chatId)
                onGone: root.show([])
            }
            GroupPage {
                anchors.fill: parent
                visible: root.topKind === "group"

                card: groupCard
                contacts: contacts
                showBack: !root.wide || root.stack.length > 1
                onBack: root.back()
                onChatRequested: chatId => root.openChatPane(chatId)
            }
            ChannelPage {
                anchors.fill: parent
                visible: root.topKind === "channel"

                card: channelCard
                channels: channels
                contacts: contacts
                showBack: !root.wide || root.stack.length > 1
                onBack: root.back()
                onChatRequested: chatId => root.openChatPane(chatId)
                onGone: root.show([])
            }
            ProfilePage {
                anchors.fill: parent
                visible: root.topKind === "profile"

                showBack: !root.wide
                onBack: root.back()
            }
            SettingsPage {
                anchors.fill: parent
                visible: root.topKind === "settings"

                transports: transports
                mesh: mesh
                nostr: nostr
                files: files
                pairing: pairing
                onExportRequested: backupFlow.startExport()
                onMergeRequested: backupFlow.startMerge()
                themeColors: root.themeColors
                showBack: !root.wide
                onBack: root.back()
            }
        }
    }

    Backup {
        id: backup
        onAccountsChanged: accounts.refresh()
    }
    BackupFlow {
        id: backupFlow
        backup: backup
    }

    CompanionDialog { id: companionDialog }
    AddContactDialog { id: addContact }
    ChannelDialogs {
        id: channelDialogs
        channels: channels
        onRefused: reason => root.toast(reason)
    }
    CreateGroupDialog { id: createGroup }

    Popup {
        id: toastBar

        parent: T.Overlay.overlay
        x: (parent.width - width) / 2
        y: parent.height - height - 24
        width: Math.min(parent.width - 32, 520)
        padding: 12
        focus: false
        closePolicy: Popup.CloseOnPressOutside
        onOpened: toastTimer.restart()

        Timer {
            id: toastTimer
            interval: 8000
            onTriggered: toastBar.close()
        }
        contentItem: Label {
            id: toastLabel
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
        }
    }

}
