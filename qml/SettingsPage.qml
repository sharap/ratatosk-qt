import QtQuick
import QtQuick.Controls.Material
import QtQuick.Dialogs
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Настройки: ступени доставки, сообщения, уведомления, тема, аккаунт.
DetailPage {
    id: page

    required property Transports transports
    required property Mesh mesh
    required property Nostr nostr
    required property Files files
    required property Pairing pairing
    signal exportRequested()
    signal mergeRequested()
    // Цвета темы на выбор: имя для настройки и сам цвет.
    required property var themeColors

    function tell(refusal) {
        notice.text = refusal
    }
    function flag(key, fallback) {
        // Счётчик читается явно: по нему привязка узнаёт о новой записи.
        return Session.prefsRev >= 0 && Session.pref(key, fallback ? "1" : "0") === "1"
    }
    function megabytes(bytes) {
        return (bytes / 1048576).toFixed(bytes < 10485760 ? 1 : 0) + " " + qsTr("МБ")
    }
    readonly property string mailStateText: {
        switch (transports.mailState) {
        case "none": return qsTr("Не настроено")
        case "connecting": return qsTr("Подключаемся")
        case "ready": return qsTr("В сети")
        case "failed": return qsTr("Не удалось подключиться")
        default: return qsTr("Не в сети")
        }
    }

    title: qsTr("Настройки")
    onVisibleChanged: if (visible) reload()

    function reload() {
        transports.refresh()
        mesh.refresh()
        nostr.refresh()
        files.refresh()
        pairing.refresh()
    }
    // Пороги автоприёма на выбор, в байтах: -1 — только вручную.
    readonly property var acceptLimits: [-1, 1048576, 5242880, 26214400, 104857600, files.maxFileBytes]
    function limitText(bytes) {
        if (bytes < 0)
            return qsTr("Никогда")
        if (bytes >= files.maxFileBytes)
            return qsTr("Всегда")
        return qsTr("до %1").arg(megabytes(bytes))
    }

    Connections {
        target: page.files
        function onSwept(count, chunks, bytes) {
            sweepResult.text = qsTr("Очищено: файлов %1, фрагментов %2, освободилось %3").arg(count).arg(chunks).arg(page.megabytes(bytes))
        }
    }
    // Разбор строк «поле, табуляция, поле…» из моделей меша и nostr.
    function table(lines) {
        return lines === "" ? [] : lines.split("\n").map(line => line.split("\t"))
    }
    readonly property var meshAlive: table(mesh.alive)
    readonly property var meshPeers: mesh.peers === "" ? [] : mesh.peers.split("\n")
    readonly property var nostrAlive: table(nostr.alive)
    readonly property var nostrRelays: nostr.relays === "" ? [] : nostr.relays.split("\n")

    function switchMesh(to) {
        const from = mesh.mode
        if (from === to)
            return
        // Что сказать до переключения, зависит от того, откуда и куда.
        const texts = []
        if (from === "embedded" && to !== "embedded")
            texts.push(mesh.nodeStopNotice)
        if (from === "off" && to !== "off")
            texts.push(mesh.warning)
        if (to === "embedded")
            texts.push(mesh.nodeNotice)
        confirm.title = qsTr("Yggdrasil")
        confirm.ask(texts, () => { page.tell(mesh.switchMode(to)); transports.refresh() })
    }

    // Состояние транспортов — пока экран открыт: команда исполняется
    // не сразу, а готовность (сеть поднялась, ящик ответил) приходит ещё
    // позже и без события.
    Timer {
        interval: 2000
        repeat: true
        running: page.visible
        onTriggered: {
            page.transports.refresh()
            page.nostr.refresh()
        }
    }
    // Живые пиры и реле — пока экран открыт.
    Timer {
        interval: 3000
        repeat: true
        running: page.visible && (page.mesh.mode === "embedded" || page.nostr.enabled)
        onTriggered: {
            page.mesh.poll()
            page.nostr.poll()
        }
    }
    Connections {
        target: page.mesh
        function onDaemonAnswered(key, refusal) {
            if (refusal !== "")
                keyRefusal.text = refusal
            else
                keyField.text = key
        }
    }

    Connections {
        target: page.transports
        function onFailed(reason) {
            page.tell(reason)
        }
    }

    component Section: Label {
        Layout.fillWidth: true
        Layout.topMargin: 12
        font.bold: true
        color: Material.accent
    }
    // Строка настройки: название, пояснение и то, чем её переключают.
    component Row: RowLayout {
        id: row

        property string name: ""
        property string hint: ""
        property color hintColor: Material.foreground
        default property alias control: slot.data

        Layout.fillWidth: true
        spacing: 12

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Label {
                Layout.fillWidth: true
                text: row.name
                font.pixelSize: 16
                wrapMode: Text.Wrap
            }
            Label {
                Layout.fillWidth: true
                visible: text !== ""
                text: row.hint
                textFormat: Text.PlainText
                color: row.hintColor
                opacity: row.hintColor === Material.foreground ? 0.7 : 1
                font.pixelSize: 12
                wrapMode: Text.Wrap
            }
        }
        Item {
            id: slot
            Layout.preferredWidth: childrenRect.width
            Layout.preferredHeight: childrenRect.height
        }
    }

    Label {
        id: notice

        Layout.fillWidth: true
        visible: text !== ""
        wrapMode: Text.Wrap
        color: Material.color(Material.Red)
    }

    // Ступени доставки, меш и пределы — дело полного клиента: у второго
    // экрана своих транспортов нет, он говорит только с телефоном.
    ColumnLayout {
        Layout.fillWidth: true
        visible: !Session.companion
        spacing: 12

    // --- Транспорты -------------------------------------------------------------

    Section { text: qsTr("Транспорты") }

    Row {
        name: qsTr("LAN транспорт")
        hint: qsTr("Подключаться к контактам в локальной сети")

        StateSwitch {
            on: page.transports.lanEnabled
            // Включение — только после слов ядра о том, что оно раскрывает.
            onAsked: want => {
                if (want)
                    lanWarning.open()
                else
                    page.tell(page.transports.setEnabled("lan", false))
            }
        }
    }
    FirewallNote {
        Layout.fillWidth: true
        visible: Qt.platform.os === "windows" && page.transports.lanEnabled
    }
    Row {
        name: qsTr("Tor транспорт")
        hint: page.transports.torBlocked !== ""
            ? qsTr("Заблокировано: %1").arg(page.transports.torBlocked)
            : page.transports.torEnabled && page.transports.torFraction >= 0 && page.transports.torFraction < 1
                ? qsTr("Подключение: %1%").arg(Math.round(page.transports.torFraction * 100))
                : page.transports.torEnabled && page.transports.onion !== ""
                    ? page.transports.onion
                    : qsTr("Использовать Tor для анонимного общения")
        hintColor: page.transports.torBlocked !== "" ? Material.color(Material.Red) : Material.foreground

        StateSwitch {
            on: page.transports.torEnabled
            onAsked: want => page.tell(page.transports.setEnabled("onion", want))
        }
    }
    Row {
        name: qsTr("Почтовый транспорт")
        hint: qsTr("Использовать электронную почту (chatmail) как резервный канал")

        StateSwitch {
            on: page.transports.mailEnabled
            enabled: page.transports.mailConfigured
            onAsked: want => page.tell(page.transports.setEnabled("mail", want))
        }
    }
    ColumnLayout {
        Layout.fillWidth: true
        Layout.leftMargin: 12
        spacing: 2

        Label {
            Layout.fillWidth: true
            text: page.mailStateText
                + (page.transports.mailAddress !== "" ? " · " + page.transports.mailAddress : "")
                + (page.transports.mailDetail !== "" ? " · " + page.transports.mailDetail : "")
            textFormat: Text.PlainText
            color: page.transports.mailState === "failed" ? Material.color(Material.Red) : Material.foreground
            opacity: page.transports.mailState === "failed" ? 1 : 0.7
            font.pixelSize: 12
            wrapMode: Text.Wrap
        }
        Label {
            Layout.fillWidth: true
            visible: page.transports.mailboxLimit > 0
            text: qsTr("Ящик занят: %1 из %2").arg(page.megabytes(page.transports.mailboxUsed)).arg(page.megabytes(page.transports.mailboxLimit))
            opacity: 0.7
            font.pixelSize: 12
        }
        Label {
            Layout.fillWidth: true
            visible: page.transports.mailboxCrowded
            text: qsTr("Ящик почти полон — письма могут перестать приходить")
            color: Material.color(Material.Orange)
            font.pixelSize: 12
            wrapMode: Text.Wrap
        }
        RowLayout {
            Button {
                flat: true
                text: page.transports.mailConfigured ? qsTr("Изменить ящик") : qsTr("Настроить почту")
                onClicked: mail.open()
            }
            Button {
                flat: true
                visible: page.transports.mailConfigured
                text: qsTr("Удалить почтовый аккаунт")
                Material.foreground: Material.Red
                onClicked: mailRemoval.open()
            }
        }
    }
    Row {
        visible: page.transports.btHasRadio
        name: qsTr("Bluetooth")
        hint: page.transports.btEnabled && !page.transports.btReady
            ? qsTr("Включено, но эфир не поднялся — проверьте, что Bluetooth-адаптер включён")
            : qsTr("Находит людей рядом по эфиру, вообще без сети")
        hintColor: page.transports.btEnabled && !page.transports.btReady
            ? Material.color(Material.Orange) : Material.foreground

        StateSwitch {
            on: page.transports.btEnabled
            onAsked: want => {
                if (!want)
                    return page.tell(page.transports.setEnabled("bt", false))
                confirm.title = qsTr("Bluetooth")
                confirm.acceptText = qsTr("Включить")
                confirm.ask([qsTr("Пока Bluetooth включён, компьютер постоянно объявляет себя в эфире и слушает его: любой рядом с Bluetooth-сканером видит, что здесь работает Ratatosk, — как в локальной сети, но без сети вовсе. Содержимое переписки эфиром не раскрывается.")],
                    () => page.tell(page.transports.setEnabled("bt", true)))
            }
        }
    }

    // --- Меш ----------------------------------------------------------------------

    Section { text: qsTr("Yggdrasil") }

    Label {
        Layout.fillWidth: true
        text: qsTr("Меш-сеть: доставка за пределами локальной сети без серверов")
        opacity: 0.7
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }
    // Один выбор на три положения: режимы взаимоисключающи.
    Flow {
        Layout.fillWidth: true
        spacing: 4

        Repeater {
            model: [
                { mode: "off", name: qsTr("Выключен") },
                { mode: "embedded", name: qsTr("Свой узел") },
                { mode: "external", name: qsTr("Внешний демон") }
            ]

            delegate: RadioButton {
                required property var modelData

                text: modelData.name
                checked: page.mesh.mode === modelData.mode
                // Положение меняет ответ ядра, а не щелчок.
                onClicked: {
                    checked = Qt.binding(() => page.mesh.mode === modelData.mode)
                    page.switchMesh(modelData.mode)
                }
            }
        }
    }
    ColumnLayout {
        Layout.fillWidth: true
        Layout.leftMargin: 12
        visible: page.mesh.mode !== "off"
        spacing: 4

        Label {
            Layout.fillWidth: true
            visible: page.mesh.key === ""
            text: qsTr("Ключ узла не задан — меш не работает")
            color: Material.color(Material.Orange)
            font.pixelSize: 12
            wrapMode: Text.Wrap
        }
        Label {
            Layout.fillWidth: true
            visible: page.mesh.address !== ""
            text: qsTr("Адрес в меше: %1").arg(page.mesh.address)
            textFormat: Text.PlainText
            font.pixelSize: 12
            wrapMode: Text.WrapAnywhere
        }
        Label {
            Layout.fillWidth: true
            visible: page.mesh.key !== ""
            text: qsTr("Ключ узла: %1").arg(page.mesh.key)
            textFormat: Text.PlainText
            opacity: 0.7
            font.pixelSize: 12
            wrapMode: Text.WrapAnywhere
        }
        // Ключ внешнего демона называет человек; свой узел заводит его сам.
        Button {
            flat: true
            visible: page.mesh.mode === "external"
            text: qsTr("Задать ключ")
            onClicked: keyDialog.open()
        }

        Label {
            Layout.fillWidth: true
            visible: page.mesh.mode === "embedded"
            text: page.meshPeers.length === 0
                ? qsTr("Пиры не заданы — узлу не с кем соединиться")
                : page.mesh.aliveKnown
                    ? qsTr("Пиры: %1 из %2 на связи").arg(page.meshAlive.filter(peer => peer[1] === "1").length).arg(page.meshAlive.length)
                    : qsTr("Пиры: %1").arg(page.meshPeers.length)
            color: page.meshPeers.length === 0 ? Material.color(Material.Orange) : Material.foreground
            font.pixelSize: 12
            wrapMode: Text.Wrap
        }
        Repeater {
            model: page.mesh.mode === "embedded" ? page.meshAlive : []

            delegate: Label {
                required property var modelData

                Layout.fillWidth: true
                text: (modelData[1] === "1" ? "● " : "○ ") + modelData[0]
                    + (modelData[2] === "1" ? " · " + qsTr("входящий") : "")
                    + (modelData[1] === "1" ? " · " + qsTr("%1 мс").arg(modelData[3]) : "")
                textFormat: Text.PlainText
                opacity: modelData[1] === "1" ? 1 : 0.6
                font.pixelSize: 12
                elide: Text.ElideMiddle
            }
        }
        Button {
            flat: true
            visible: page.mesh.mode === "embedded"
            text: qsTr("Изменить пиров")
            onClicked: peersDialog.open()
        }
    }
    // Чтобы войти в меш, нужно назвать чужие узлы — а человеку, который
    // не знает слова «yggdrasil», назвать их нечем. У внешнего демона
    // пиры свои, и подбирать их ему не нам.
    Row {
        visible: page.mesh.mode !== "external"
        name: qsTr("Подобрать узлы поближе")
        hint: qsTr("Принесём публичный список и покажем узлы в вашей стране. Выбираете вы: узел видит, от кого и кому идут ваши пакеты.")

        Button {
            flat: true
            text: qsTr("Подобрать")
            onClicked: nearbyDialog.start("peers")
        }
    }

    // --- Nostr ----------------------------------------------------------------------

    Section { text: qsTr("Nostr") }

    Row {
        name: qsTr("Nostr")
        hint: qsTr("Доставка через реле, когда собеседник не в сети")

        StateSwitch {
            on: page.nostr.enabled
            onAsked: want => {
                if (!want)
                    return page.tell(page.nostr.switchOn(false))
                confirm.title = qsTr("Nostr")
                confirm.acceptText = qsTr("Включить")
                confirm.ask([page.nostr.warning, page.nostr.noFilesNotice],
                    () => page.tell(page.nostr.switchOn(true)))
            }
        }
    }
    Row {
        name: qsTr("Подобрать реле")
        hint: qsTr("Спросим, какие реле бывают, и проверим каждое. Выбираете вы: реле видит, кто с кем переписывается.")

        Button {
            flat: true
            text: qsTr("Подобрать")
            onClicked: nearbyDialog.start("relays")
        }
    }
    ColumnLayout {
        Layout.fillWidth: true
        Layout.leftMargin: 12
        visible: page.nostr.enabled
        spacing: 4

        Label {
            Layout.fillWidth: true
            visible: page.nostr.npub !== ""
            text: qsTr("Ключ: %1").arg(page.nostr.npub)
            textFormat: Text.PlainText
            opacity: 0.7
            font.pixelSize: 12
            wrapMode: Text.WrapAnywhere
        }
        Label {
            Layout.fillWidth: true
            text: page.nostrRelays.length === 0
                ? qsTr("Реле не заданы — ступень не работает")
                : page.nostr.aliveKnown
                    ? qsTr("Реле: %1 из %2 на связи").arg(page.nostrAlive.filter(relay => relay[1] === "1").length).arg(page.nostrAlive.length)
                    : qsTr("Реле: %1").arg(page.nostrRelays.length)
            color: page.nostrRelays.length === 0 ? Material.color(Material.Orange) : Material.foreground
            font.pixelSize: 12
            wrapMode: Text.Wrap
        }
        Repeater {
            model: page.nostrAlive

            delegate: Label {
                required property var modelData

                Layout.fillWidth: true
                text: (modelData[1] === "1" ? "● " : "○ ") + modelData[0]
                    + (modelData[2] !== "" ? " · " + modelData[2] : "")
                textFormat: Text.PlainText
                opacity: modelData[1] === "1" ? 1 : 0.6
                font.pixelSize: 12
                elide: Text.ElideMiddle
            }
        }
        Label {
            Layout.fillWidth: true
            visible: page.nostr.advertised !== ""
            text: qsTr("В карточку уходят первые %1: %2").arg(page.nostr.advertised.split("\n").length).arg(page.nostr.advertised.split("\n").join(", "))
            textFormat: Text.PlainText
            opacity: 0.7
            font.pixelSize: 12
            wrapMode: Text.WrapAnywhere
        }
        Button {
            flat: true
            text: qsTr("Изменить реле")
            onClicked: relaysDialog.open()
        }
        Row {
            name: qsTr("Мимо Tor")
            hint: qsTr("Только там, где Tor недоступен")

            StateSwitch {
                on: page.nostr.direct
                onAsked: want => {
                    if (!want)
                        return page.tell(page.nostr.switchDirect(false))
                    confirm.title = qsTr("Мимо Tor")
                    confirm.acceptText = qsTr("Включить")
                    confirm.ask([page.nostr.directWarning], () => page.tell(page.nostr.switchDirect(true)))
                }
            }
        }
    }

    // --- Пределы отдачи -----------------------------------------------------------

    Section { text: qsTr("Пределы отдачи") }

    Label {
        Layout.fillWidth: true
        text: qsTr("Сколько блоков в минуту вы отдаёте: одному и всем вместе. Сервера здесь нет, значит ограничителя частоты нет ни у кого, кроме вас самих.")
        opacity: 0.7
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: 12

        Field {
            id: perPeer
            Layout.fillWidth: true
            placeholderText: qsTr("Одному")
            text: page.transports.givePerPeer
            inputMethodHints: Qt.ImhDigitsOnly
            validator: IntValidator { bottom: 0 }
        }
        Field {
            id: total
            Layout.fillWidth: true
            placeholderText: qsTr("Всем")
            text: page.transports.giveTotal
            inputMethodHints: Qt.ImhDigitsOnly
            validator: IntValidator { bottom: 0 }
        }
        Button {
            flat: true
            enabled: perPeer.acceptableInput && total.acceptableInput
                && (Number(perPeer.text) !== page.transports.givePerPeer || Number(total.text) !== page.transports.giveTotal)
            text: qsTr("Сохранить")
            onClicked: page.tell(page.transports.setGivingLimits(Number(perPeer.text), Number(total.text)))
        }
    }

    }

    // --- Файлы ----------------------------------------------------------------------

    // --- Второй экран ---------------------------------------------------------------

    Section {
        visible: Session.companion
        text: qsTr("Второй экран")
    }
    Row {
        visible: Session.companion
        name: qsTr("Хранить копию переписки на этом компьютере")
        hint: Session.companionCache
            ? qsTr("Выключение стирает уже сохранённое. Без копии окно показывает только то, что приехало с телефона в этот раз.")
            : qsTr("Сохранять копию переписки на этом компьютере для работы без телефона")

        StateSwitch {
            on: Session.companionCache
            onAsked: want => {
                if (!want)
                    return page.tell(Session.switchCompanionCache(false))
                // Чего это шифрование не даёт — до включения.
                confirm.title = qsTr("Что даёт и чего не даёт этот файл")
                confirm.acceptText = qsTr("Включить")
                confirm.ask([qsTr("Копия переписки шифруется, но ключ выводится из ссылки сопряжения, которая лежит на этой же машине. Значит защита работает против скопированного файла и резервной копии — и не работает против забранного компьютера.")],
                    () => page.tell(Session.switchCompanionCache(true)))
            }
        }
    }
    Label {
        Layout.fillWidth: true
        visible: Session.companion
        text: qsTr("Обычно телефон находит второй экран сам. Если он в другой сети, за VPN или в гостевом Wi-Fi, введите на телефоне эти значения руками.")
        opacity: 0.7
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }
    Label {
        Layout.fillWidth: true
        visible: Session.companion
        text: qsTr("Порт") + ": " + Session.endpointPort + "\n" + qsTr("Ключ этого экрана") + ": " + Session.endpointKey
        textFormat: Text.PlainText
        font.family: "monospace"
        font.pixelSize: 12
        wrapMode: Text.WrapAnywhere
    }
    Button {
        visible: Session.companion
        flat: true
        text: qsTr("Копировать")
        onClicked: {
            clipboard.text = Session.endpointKey
            clipboard.selectAll()
            clipboard.copy()
        }
    }
    TextEdit { id: clipboard; visible: false }

    Section { text: qsTr("Настройки файлов") }

    // Порог автоприёма хранит ядро полного клиента; у второго экрана
    // файлы принимает телефон.
    Row {
        visible: !Session.companion
        name: qsTr("Автоприем файлов до")

        ComboBox {
            // Порог, которого нет в списке, показан как есть — первым.
            readonly property var options: page.acceptLimits.indexOf(page.files.autoAccept) >= 0
                ? page.acceptLimits : [page.files.autoAccept].concat(page.acceptLimits)

            width: 150
            model: options.map(bytes => page.limitText(bytes))
            currentIndex: options.indexOf(page.files.autoAccept)
            onActivated: index => page.tell(page.files.setAutoAcceptBytes(options[index]))
        }
    }
    Row {
        name: qsTr("Папка для загрузок")
        hint: page.files.downloadDir !== "" ? page.files.downloadDir : qsTr("Загрузки/Ratatosk")

        RowLayout {
            Button {
                flat: true
                text: qsTr("Изменить")
                onClicked: folder.open()
            }
            Button {
                flat: true
                visible: page.files.downloadDir !== ""
                text: qsTr("Сбросить")
                onClicked: page.files.setDownloadFolder("")
            }
        }
    }
    Row {
        visible: !Session.companion
        name: qsTr("Очистить потерянные файлы")
        hint: qsTr("Удаляет фрагменты вложений, которые больше ни к чему не относятся.")

        Button {
            flat: true
            text: qsTr("Очистить")
            onClicked: {
                sweepResult.text = ""
                page.files.sweep()
            }
        }
    }
    Label {
        id: sweepResult

        Layout.fillWidth: true
        visible: text !== ""
        opacity: 0.7
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }

    // --- Сообщения ----------------------------------------------------------------

    Section { text: qsTr("Сообщения") }

    Row {
        name: qsTr("Отправлять по Ctrl+Enter")
        hint: qsTr("Enter будет переносить строку. Выключено — Enter отправляет, Shift+Enter переносит.")

        Switch {
            checked: page.flag("send_ctrl_enter", false)
            onToggled: Session.setPref("send_ctrl_enter", checked ? "1" : "0")
        }
    }

    // --- Уведомления ----------------------------------------------------------------

    Section { text: qsTr("Конфиденциальность уведомлений") }

    Label {
        Layout.fillWidth: true
        text: qsTr("Управляйте информацией, отображаемой в системных уведомлениях.")
        opacity: 0.7
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }
    Row {
        name: qsTr("Показывать имя отправителя")

        Switch {
            checked: page.flag("notify_name." + Session.selectedId, true)
            onToggled: Session.setPref("notify_name." + Session.selectedId, checked ? "1" : "0")
        }
    }
    Row {
        name: qsTr("Показывать текст сообщения")

        Switch {
            checked: page.flag("notify_text." + Session.selectedId, true)
            onToggled: Session.setPref("notify_text." + Session.selectedId, checked ? "1" : "0")
        }
    }

    // --- Тема ------------------------------------------------------------------------

    Section { text: qsTr("Тема чата") }

    Label {
        text: qsTr("Цвет темы")
        font.pixelSize: 16
    }
    Flow {
        Layout.fillWidth: true
        spacing: 8

        Repeater {
            model: page.themeColors

            delegate: Rectangle {
                id: swatch

                required property var modelData
                readonly property bool chosen: Session.prefsRev >= 0
                    && Session.pref("theme_color", "") === modelData.name

                width: 40
                height: 40
                radius: 20
                color: modelData.color
                border.width: chosen ? 3 : 0
                border.color: Material.foreground

                Label {
                    anchors.centerIn: parent
                    visible: swatch.modelData.name === ""
                    text: qsTr("Авто")
                    color: "white"
                    font.pixelSize: 10
                }
                TapHandler {
                    onTapped: Session.setPref("theme_color", swatch.modelData.name)
                }
            }
        }
    }

    Row {
        id: backdropRow

        readonly property string chosen: Session.prefsRev >= 0 ? Session.pref("chat_bg", "") : ""

        name: qsTr("Фон переписки")
        hint: chosen === "" ? qsTr("Без картинки")
            : decodeURIComponent(chosen.substring(chosen.lastIndexOf("/") + 1))
    }
    // Кнопки своей строкой: рядом с названием на узком экране им двоим
    // места нет — они наезжали друг на друга.
    Flow {
        Layout.fillWidth: true
        spacing: 8

        Button {
            flat: true
            text: qsTr("Выбрать картинку")
            onClicked: backdropDialog.open()
        }
        Button {
            flat: true
            visible: backdropRow.chosen !== ""
            text: qsTr("Убрать фон")
            onClicked: Session.setPref("chat_bg", "")
        }
    }
    ColumnLayout {
        Layout.fillWidth: true
        visible: backdropRow.chosen !== ""
        spacing: 0

        Label {
            text: qsTr("Плотность фона: %1%").arg(Math.round(backdropSlider.value))
            opacity: 0.7
            font.pixelSize: 12
        }
        Slider {
            id: backdropSlider

            Layout.fillWidth: true
            from: 5
            to: 100
            stepSize: 5
            value: Session.prefsRev >= 0 ? Number(Session.pref("chat_bg_opacity", "100")) : 100
            // Запись — когда палец отпущен, а не на каждый шаг.
            onPressedChanged: if (!pressed) Session.setPref("chat_bg_opacity", String(Math.round(value)))
        }
    }
    FileDialog {
        id: backdropDialog

        title: qsTr("Фон переписки")
        nameFilters: [qsTr("Картинки") + " (*.png *.jpg *.jpeg *.webp *.bmp)"]
        // Хранится адрес файла, а не копия: картинка остаётся там, где лежит.
        onAccepted: Session.setPref("chat_bg", selectedFile.toString())
    }

    Section {
        visible: !Session.companion
        text: qsTr("Сопряжённые устройства")
    }
    PairedDevices {
        Layout.fillWidth: true
        visible: !Session.companion
        pairing: page.pairing
        onRefused: reason => page.tell(reason)
    }

    // Резервная копия — архив своей базы; у второго экрана базы нет.
    ColumnLayout {
        Layout.fillWidth: true
        visible: !Session.companion
        spacing: 12

    // --- Резервная копия -----------------------------------------------------------

    Section { text: qsTr("Резервная копия") }

    Label {
        Layout.fillWidth: true
        text: qsTr("Единственный способ перенести переписку на другое устройство: синхронизации и облака нет.")
        opacity: 0.7
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: 8

        Button {
            Layout.fillWidth: true
            flat: true
            text: qsTr("Сохранить архив")
            onClicked: page.exportRequested()
        }
        Button {
            Layout.fillWidth: true
            flat: true
            text: qsTr("Добавить контакты из архива")
            onClicked: page.mergeRequested()
        }
    }

    }

    // --- Аккаунт -----------------------------------------------------------------------

    Section { text: qsTr("Аккаунт") }

    Button {
        Layout.fillWidth: true
        flat: true
        text: qsTr("Сменить аккаунт")
        onClicked: Session.logout()
    }
    // Забыть телефон на этом компьютере: ссылку и сохранённую копию.
    Button {
        Layout.fillWidth: true
        visible: Session.companion
        flat: true
        text: qsTr("Отвязать и сменить аккаунт")
        Material.foreground: Material.Red
        onClicked: Session.removePairing(Session.selectedId)
    }
    Button {
        Layout.fillWidth: true
        flat: true
        text: qsTr("Выход")
        onClicked: Qt.quit()
    }

    // --- Диалоги -------------------------------------------------------------------------

    Dialog {
        id: lanWarning

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Видимость в LAN")
        onAccepted: page.tell(page.transports.setEnabled("lan", true))

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: Session.lanNotice
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
            }
            FirewallNote {
                Layout.fillWidth: true
                ahead: true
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
                text: qsTr("Включить")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    Dialog {
        id: mailRemoval

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Удалить почтовый аккаунт")
        onAccepted: page.tell(page.transports.clearMailAccount())

        ColumnLayout {
            anchors.fill: parent

            Label {
                Layout.fillWidth: true
                text: qsTr("Вы уверены, что хотите удалить настройки почты?")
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
                text: qsTr("Удалить")
                Material.foreground: Material.Red
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    FolderDialog {
        id: folder

        title: qsTr("Папка для загрузок")
        onAccepted: page.files.setDownloadFolder(selectedFolder)
    }

    NoticeDialog {
        id: confirm
        onClosed: acceptText = qsTr("Продолжить")
    }

    Nearby { id: nearby }
    NearbyDialog {
        id: nearbyDialog

        nearby: nearby
        mesh: page.mesh
        nostr: page.nostr
        transports: page.transports
        onTold: text => page.tell(text)
    }

    LinesDialog {
        id: peersDialog

        title: qsTr("Пиры встроенного узла")
        hint: qsTr("По одному на строку: tcp://узел:порт, tls://…, quic://… Пир видит, кто кому пишет в меше, — выбирайте тех, кому доверяете.")
        lines: page.mesh.peers
        apply: text => page.mesh.applyPeers(text)
    }
    LinesDialog {
        id: relaysDialog

        title: qsTr("Реле nostr")
        hint: qsTr("По одному на строку: wss://relay.example (схему можно не писать). Несколько реле делят след переписки между собой. Открытый ws:// — только до этого компьютера.")
        lines: page.nostr.relays
        apply: text => page.nostr.applyRelays(text)
    }

    Dialog {
        id: keyDialog

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 480)
        modal: true
        title: qsTr("Ключ узла Yggdrasil")
        onAboutToShow: {
            keyField.text = page.mesh.key
            keyRefusal.text = ""
        }

        ColumnLayout {
            anchors.fill: parent
            spacing: 8

            Label {
                Layout.fillWidth: true
                text: qsTr("Открытый ключ вашего демона: поле key в выводе `yggdrasilctl getSelf`. Из адреса 200::/7 ключ вывести нельзя.")
                wrapMode: Text.Wrap
                opacity: 0.7
                font.pixelSize: 12
            }
            Field {
                id: keyField
                Layout.fillWidth: true
                placeholderText: qsTr("Ключ (64 hex-символа)")
                font.family: "monospace"
                font.pixelSize: 12
                inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
            }
            Label {
                id: keyRefusal
                Layout.fillWidth: true
                visible: text !== ""
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                color: Material.color(Material.Red)
            }
            Button {
                flat: true
                text: qsTr("Взять у yggdrasilctl")
                onClicked: {
                    keyRefusal.text = ""
                    page.mesh.askDaemon()
                }
            }
        }

        footer: DialogButtons {
            Button {
                flat: true
                enabled: keyField.text.trim() !== ""
                text: qsTr("Сохранить")
                onClicked: {
                    keyRefusal.text = page.mesh.applyKey(keyField.text)
                    if (keyRefusal.text === "")
                        keyDialog.close()
                }
            }
            Button {
                flat: true
                text: qsTr("Отмена")
                onClicked: keyDialog.reject()
            }
            Button {
                flat: true
                visible: page.mesh.key !== ""
                text: qsTr("Снять ключ")
                Material.foreground: Material.Red
                onClicked: {
                    keyRefusal.text = page.mesh.applyKey("")
                    if (keyRefusal.text === "")
                        keyDialog.close()
                }
            }
        }
    }

    MailDialog {
        id: mail

        transports: page.transports
        nearby: nearby
        onRefused: reason => page.tell(reason)
    }
}
