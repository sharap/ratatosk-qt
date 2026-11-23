import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// О канале: порода, ссылка, раздача — у каждого читателя; заявки, впущенные,
// права, цена слова и ключ — у владельца и тех, кому он это доверил.
DetailPage {
    id: page

    required property ChannelCard card
    required property Channels channels
    // Контакты — выбрать, кого впустить и кому выдать право.
    property var contacts: null
    signal chatRequested(string chatId)
    signal gone()

    function rows(lines) {
        return lines === "" ? [] : lines.split("\n").map(line => line.split("\t"))
    }
    readonly property var requestRows: rows(card.requests)
    readonly property var admitRows: rows(card.admits)
    readonly property var grantRows: rows(card.grants)
    readonly property var seedRows: rows(card.seeds)
    readonly property bool isPrivate: card.kind === "private"

    function tell(refusal) {
        notice.text = refusal
    }
    function day(ms) {
        return new Date(ms).toLocaleDateString(Qt.locale(), "d MMMM yyyy")
    }
    function copy(text) {
        clipboard.text = text
        clipboard.selectAll()
        clipboard.copy()
    }
    function rightsText(grant) {
        const names = []
        if (grant[2] === "1") names.push(qsTr("Писать"))
        if (grant[3] === "1") names.push(qsTr("Впускать читателей"))
        if (grant[4] === "1") names.push(qsTr("Исключать"))
        if (grant[5] === "1") names.push(qsTr("Править представление"))
        return names.length > 0 ? names.join(", ") : qsTr("Ничего: право снимается")
    }

    title: qsTr("О канале")

    TextEdit { id: clipboard; visible: false }

    component Section: Label {
        Layout.fillWidth: true
        Layout.topMargin: 12
        font.bold: true
        color: Material.accent
    }
    component Note: Label {
        Layout.fillWidth: true
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        opacity: 0.7
        font.pixelSize: 12
    }

    Label {
        Layout.fillWidth: true
        visible: !page.card.known
        text: qsTr("Вы больше не читаете этот канал")
        font.pixelSize: 18
        wrapMode: Text.Wrap
    }

    Avatar {
        Layout.alignment: Qt.AlignHCenter
        visible: page.card.known
        size: 128
        group: true
        source: page.card.avatar
        name: page.card.title
    }
    RowLayout {
        Layout.alignment: Qt.AlignHCenter
        visible: page.card.known && page.card.canEdit

        Button {
            flat: true
            text: qsTr("Сменить картинку")
            onClicked: picker.open()
        }
        Button {
            flat: true
            visible: page.card.avatar !== ""
            text: qsTr("Удалить фото")
            onClicked: page.tell(page.card.setAvatarFile(""))
        }
    }
    Label {
        Layout.fillWidth: true
        visible: page.card.known
        horizontalAlignment: Text.AlignHCenter
        text: page.card.title !== "" ? page.card.title : qsTr("Канал — его представление ещё не приехало")
        textFormat: Text.PlainText
        font.pixelSize: 22
        wrapMode: Text.Wrap
    }
    Note {
        visible: page.card.known
        horizontalAlignment: Text.AlignHCenter
        text: page.card.kind === "open" ? qsTr("Открытый: читает любой, кому дали ссылку")
            : page.card.kind === "private" ? (page.card.mine
                ? qsTr("По приглашению: читателей впускаете вы")
                : qsTr("По приглашению: читателей впускает владелец"))
            : qsTr("Пока неизвестна: представление канала ещё не приехало")
    }
    // Чем объяснить тишину — один признак и слова ядра.
    Label {
        Layout.fillWidth: true
        visible: page.card.known && page.card.signalText !== ""
        horizontalAlignment: Text.AlignHCenter
        text: page.card.signalText
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: Material.color(Material.Orange)
    }

    Label {
        id: notice

        Layout.fillWidth: true
        visible: text !== ""
        wrapMode: Text.Wrap
        color: Material.color(Material.Red)
    }

    Button {
        Layout.fillWidth: true
        visible: page.card.known
        highlighted: true
        text: qsTr("Открыть чат")
        onClicked: page.chatRequested(page.card.chatId)
    }
    // Отдельной строкой: на узком экране три кнопки в ряд не читаются.
    Flow {
        Layout.fillWidth: true
        visible: page.card.known
        spacing: 8

        Button {
            flat: true
            text: qsTr("Показать ссылку")
            onClicked: linkDialog.ask()
        }
        Button {
            flat: true
            visible: page.card.canEdit
            text: qsTr("Переименовать канал")
            onClicked: rename.open()
        }
    }

    // --- Что с каналом сейчас ------------------------------------------------------

    ColumnLayout {
        Layout.fillWidth: true
        visible: page.card.known
        spacing: 2

        Note {
            visible: page.card.rightsUntilMs > 0 && page.card.canWrite
            text: qsTr("Ваше право писать — до %1").arg(page.day(page.card.rightsUntilMs))
        }
        Note {
            visible: page.card.ownerUnseen
            text: qsTr("От владельца давно ничего не приходило")
            color: Material.color(Material.Orange)
            opacity: 1
        }
        // Себе не раздают: у своего канала источников не считают.
        Note {
            visible: page.card.sourcesNow >= 0
            text: page.card.sourcesNow === 0
                ? qsTr("Никто из достижимых не отдаёт этот канал")
                : qsTr("Источников сейчас: %1").arg(page.card.sourcesNow)
        }
        Note {
            visible: page.card.sourcesNow >= 0
            text: qsTr("Знаем записей каталога: %1").arg(page.card.seedsKnown)
        }
        Note {
            visible: page.card.awaitingBlocks > 0
            text: qsTr("Объявлено и ещё едет: %1").arg(page.card.awaitingBlocks)
        }
    }

    // --- Раздача: дело каждого читателя ------------------------------------------

    Section {
        visible: page.card.known
        text: qsTr("Раздача канала")
    }
    Repeater {
        model: page.card.known ? [
            { mode: "quiet", name: qsTr("Тихо (умолчание)"), hint: qsTr("Адрес не объявлен, набрать вас нельзя, но тем, к кому подключились сами, отдаёте наравне со всеми.") },
            { mode: "announced", name: qsTr("Объявленный сид"), hint: qsTr("Адрес уходит в каталог, набирают незнакомые, отдаёте всякому, кто спросил.") },
            { mode: "off", name: qsTr("Не раздаём: никому"), hint: qsTr("Канал читается по-прежнему — выключается раздача, а не подписка.") }
        ] : []

        delegate: ColumnLayout {
            required property var modelData

            Layout.fillWidth: true
            spacing: 0

            RadioButton {
                text: modelData.name
                checked: page.card.seeding === modelData.mode
                // Положение меняет ответ ядра, а не щелчок.
                onClicked: {
                    checked = Qt.binding(() => page.card.seeding === modelData.mode)
                    if (page.card.seeding === modelData.mode)
                        return
                    // До объявления себя раздающим — слова ядра.
                    confirm.title = qsTr("Раздача канала")
                    confirm.ask(modelData.mode === "announced" ? [page.channels.seedingNotice] : [],
                        () => page.tell(page.card.applySeeding(modelData.mode)))
                }
            }
            Note {
                Layout.leftMargin: 44
                text: modelData.hint
            }
        }
    }
    RowLayout {
        Layout.fillWidth: true
        visible: page.card.known && page.card.seeding !== "off"
        spacing: 12

        Label {
            Layout.fillWidth: true
            text: qsTr("Кому отдавать")
        }
        ComboBox {
            readonly property var levels: ["everyone", "contacts", "verified"]

            Layout.preferredWidth: 240
            model: [qsTr("Всем, кто спросил (умолчание)"), qsTr("Только контактам"), qsTr("Только сверенным")]
            currentIndex: levels.indexOf(page.card.sharing)
            onActivated: index => {
                const level = levels[index]
                currentIndex = Qt.binding(() => levels.indexOf(page.card.sharing))
                // До сужения круга: платит не только тот, кто настраивал.
                confirm.title = qsTr("Кому отдавать")
                confirm.ask(index > levels.indexOf(page.card.sharing) ? [page.channels.sharingLevelNotice] : [],
                    () => page.tell(page.card.applySharing(level)))
            }
        }
    }
    Note {
        visible: page.card.known && page.card.sharing === "verified" && page.card.seeding !== "off"
        text: qsTr("Только сверенным — их обычно единицы, это ближе к «не раздавать»")
    }
    Label {
        visible: page.card.known
        text: qsTr("Кто ещё раздаёт")
        font.pixelSize: 13
    }
    Note {
        visible: page.card.known && page.seedRows.length === 0
        text: qsTr("Никто не объявлялся")
    }
    Repeater {
        model: page.seedRows

        delegate: Note {
            required property var modelData

            text: modelData[0].substring(0, 12) + "… · " + qsTr("объявлен до %1").arg(page.day(Number(modelData[1])))
                + (modelData[2] === "1" ? "" : " · " + qsTr("карточку проверить было нечем"))
        }
    }

    // --- Кто внутри: заявки и впущенные (канал по приглашению) -------------------

    Section {
        visible: page.card.known && page.isPrivate && page.card.canAdmit
        text: qsTr("Просятся внутрь")
    }
    Note {
        visible: page.card.known && page.isPrivate && page.card.canAdmit
        text: page.requestRows.length === 0
            ? qsTr("Никто не просится")
            : qsTr("Отказа не отправить: отказ — это молчание.")
    }
    Repeater {
        model: page.card.canAdmit ? page.requestRows : []

        delegate: RowLayout {
            required property var modelData

            Layout.fillWidth: true
            spacing: 12

            Avatar {
                size: 32
                name: modelData[1]
            }
            Label {
                Layout.fillWidth: true
                text: modelData[1]
                textFormat: Text.PlainText
                elide: Text.ElideRight
            }
            Button {
                flat: true
                text: qsTr("Впустить")
                onClicked: page.tell(page.card.admit(modelData[0]))
            }
        }
    }
    Button {
        visible: page.card.known && page.isPrivate && page.card.canAdmit
        flat: true
        text: qsTr("Впустить контакт")
        onClicked: admitPicker.open()
    }

    Section {
        visible: page.card.known && page.isPrivate && page.card.mine
        text: qsTr("Впущенные читатели")
    }
    Note {
        visible: page.card.known && page.isPrivate && page.card.mine && page.admitRows.length === 0
        text: qsTr("Пока никого")
    }
    Repeater {
        model: page.card.mine ? page.admitRows : []

        delegate: RowLayout {
            required property var modelData

            Layout.fillWidth: true
            spacing: 12

            Avatar {
                size: 32
                name: modelData[1]
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                Label {
                    Layout.fillWidth: true
                    text: modelData[1]
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                }
                Note {
                    visible: modelData[2] !== ""
                    text: qsTr("впустил %1").arg(modelData[2])
                }
            }
            Button {
                flat: true
                text: qsTr("Права")
                onClicked: rights.edit(modelData[0], modelData[1], null)
            }
        }
    }

    // --- Выданные права -----------------------------------------------------------

    Section {
        visible: page.card.known && page.card.mine
        text: qsTr("Выданные права")
    }
    Note {
        visible: page.card.known && page.card.mine && page.card.grantsExpiring > 0
        text: qsTr("Истекают в течение месяца: %1. Продлите, пока не поздно.").arg(page.card.grantsExpiring)
        color: Material.color(Material.Orange)
        opacity: 1
    }
    Note {
        visible: page.card.known && page.card.mine && page.grantRows.length === 0
        text: qsTr("Никому ничего не выдано")
    }
    Repeater {
        model: page.card.mine ? page.grantRows : []

        delegate: RowLayout {
            required property var modelData

            Layout.fillWidth: true
            spacing: 12

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                Label {
                    Layout.fillWidth: true
                    text: modelData[1]
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                }
                Note {
                    text: page.rightsText(modelData) + " · "
                        + (modelData[7] === "1" ? qsTr("до %1").arg(page.day(Number(modelData[6]))) : qsTr("истекло"))
                }
            }
            Button {
                flat: true
                text: qsTr("Права")
                onClicked: rights.edit(modelData[0], modelData[1], modelData)
            }
        }
    }
    Button {
        visible: page.card.known && page.card.mine
        flat: true
        text: qsTr("Добавить соавтора")
        onClicked: authorPicker.open()
    }

    // --- Цена слова и ключ чтения -------------------------------------------------

    Section {
        visible: page.card.known && (page.card.mine || page.card.mayRotate)
        text: qsTr("Цена слова")
    }
    RowLayout {
        Layout.fillWidth: true
        visible: page.card.known && page.card.mine

        Label {
            Layout.fillWidth: true
            text: page.card.powBits > 0
                ? qsTr("Сейчас: %1 бит").arg(page.card.powBits)
                : qsTr("Сейчас: работа не требуется")
        }
        Button {
            flat: true
            text: qsTr("Изменить")
            onClicked: pow.open()
        }
    }
    Note {
        visible: page.card.known && page.card.rotationOverdue
        text: qsTr("Ключу чтения больше месяца")
        color: Material.color(Material.Orange)
        opacity: 1
    }
    Button {
        visible: page.card.known && page.card.mayRotate
        flat: true
        text: qsTr("Повернуть ключ чтения")
        onClicked: {
            // До поворота — слова ядра о последствиях.
            confirm.title = qsTr("Повернуть ключ чтения")
            confirm.ask([page.channels.keyRotationNotice], () => page.tell(page.card.rotateKey()))
        }
    }

    Button {
        Layout.fillWidth: true
        Layout.topMargin: 12
        visible: page.card.known
        flat: true
        text: qsTr("Очистить чат")
        onClicked: {
            confirm.title = qsTr("Очистить чат")
            confirm.ask([qsTr("Это удалит все сообщения в этом чате. Действие нельзя отменить.")],
                () => page.tell(page.card.clearChat()))
        }
    }
    Button {
        Layout.fillWidth: true
        visible: page.card.known
        flat: true
        text: qsTr("Отписаться")
        Material.foreground: Material.Red
        onClicked: {
            // Сказать об архиве надо до отписки.
            confirm.title = qsTr("Отписаться")
            confirm.acceptText = qsTr("Отписаться")
            confirm.ask([qsTr("Вместе с чатом уйдёт и архив: ключи чтения хранятся здесь и больше нигде. Вернувшись по той же ссылке, вы прочтёте только то, что приедет заново.")],
                () => {
                    const refusal = page.card.unsubscribe()
                    page.tell(refusal)
                    if (refusal === "")
                        page.gone()
                })
        }
    }

    // --- Диалоги ---------------------------------------------------------------------

    NoticeDialog {
        id: confirm
        onClosed: acceptText = qsTr("Продолжить")
    }

    AvatarPicker {
        id: picker

        title: qsTr("Картинка канала")
        apply: path => page.card.setAvatarFile(path)
        onRefused: reason => page.tell(reason)
    }

    Dialog {
        id: rename

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        title: qsTr("Переименовать канал")
        onAboutToShow: newTitle.text = page.card.title
        onOpened: newTitle.forceActiveFocus()
        onAccepted: page.tell(page.card.rename(newTitle.text))

        ColumnLayout {
            anchors.fill: parent

            Field {
                id: newTitle
                Layout.fillWidth: true
                placeholderText: qsTr("Название канала")
                maximumLength: Session.maxGroupTitle
                onAccepted: if (text.trim() !== "") rename.accept()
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
                enabled: newTitle.text.trim() !== ""
                text: qsTr("Сохранить")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    // Ссылка собирается в момент показа и только после слов о том, что в ней.
    Dialog {
        id: linkDialog

        property string link: ""

        function ask() {
            link = ""
            open()
        }

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 480)
        height: Math.min(parent.height - 32, implicitHeight)
        modal: true
        title: qsTr("Ссылка на канал")

        Flickable {
            anchors.fill: parent
            implicitHeight: linkForm.implicitHeight
            contentHeight: linkForm.implicitHeight
            clip: true

            ColumnLayout {
                id: linkForm

                width: parent.width
                spacing: 10

                Label {
                    Layout.fillWidth: true
                    text: page.channels.sharingNotice
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                }
                Label {
                    Layout.fillWidth: true
                    visible: page.card.kind === "open"
                    text: qsTr("В этой ссылке ключ чтения: любой, к кому она попадёт, будет читать канал.")
                    wrapMode: Text.Wrap
                    color: Material.color(Material.Orange)
                }
                TextArea {
                    Layout.fillWidth: true
                    visible: linkDialog.link !== ""
                    text: linkDialog.link
                    readOnly: true
                    selectByMouse: true
                    persistentSelection: true
                    wrapMode: TextEdit.WrapAnywhere
                    font.pixelSize: 12

                    TextTools { edit: parent }
                }
                QrCode {
                    readonly property int side: Math.min(300, linkDialog.parent.width - 96)

                    Layout.preferredWidth: side
                    Layout.preferredHeight: side
                    Layout.alignment: Qt.AlignHCenter
                    visible: linkDialog.link !== "" && fits
                    text: linkDialog.visible ? linkDialog.link : ""
                }
            }
        }

        footer: DialogButtons {
            Button {
                flat: true
                visible: linkDialog.link === ""
                text: qsTr("Показать ссылку")
                onClicked: {
                    const answer = page.card.link()
                    if (answer.startsWith("!")) {
                        page.tell(qsTr("Не удалось собрать ссылку") + ": " + answer.substring(1))
                        linkDialog.close()
                    } else {
                        linkDialog.link = answer
                    }
                }
            }
            Button {
                flat: true
                visible: linkDialog.link !== ""
                text: qsTr("Копировать")
                onClicked: page.copy(linkDialog.link)
            }
            Button {
                flat: true
                text: qsTr("Закрыть")
                onClicked: linkDialog.reject()
            }
        }
    }

    PickChatDialog {
        id: admitPicker

        title: qsTr("Впустить контакт")
        notice: qsTr("Ключ чтения уедет ему без всякой ссылки: он запечатывается на его карточку, поэтому впустить так можно только контакт.")
        emptyText: qsTr("Все ваши контакты уже впущены")
        model: page.contacts
        answerRole: "peerIk"
        hidden: page.admitRows.map(row => row[0])
        onPicked: peerIk => page.tell(page.card.admit(peerIk))
    }
    PickChatDialog {
        id: authorPicker

        title: qsTr("Добавить соавтора")
        notice: qsTr("Выдать контакту право писать в этом канале. В открытом канале списка читателей нет — читает любой, у кого есть ссылка, — поэтому соавтора выбирают из контактов.")
        model: page.contacts
        answerRole: "peerIk"
        hidden: page.grantRows.map(row => row[0])
        onPicked: peerIk => rights.edit(peerIk, "", ["", "", "1", "0", "0", "0", "0", "0"])
    }

    // Права: набор и срок. Срок обязателен — непродлённое право истекает само.
    Dialog {
        id: rights

        property string ik: ""
        property string who: ""
        // Сколько суток действует выдача.
        property int termDays: 30

        function edit(ik, who, grant) {
            rights.ik = ik
            rights.who = who
            canWrite.checked = grant !== null && grant[2] === "1"
            canAdmit.checked = grant !== null && grant[3] === "1"
            canEvict.checked = grant !== null && grant[4] === "1"
            canEdit.checked = grant !== null && grant[5] === "1"
            termDays = 30
            open()
        }

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 460)
        height: Math.min(parent.height - 32, implicitHeight)
        modal: true
        title: who !== "" ? qsTr("Права") + ": " + who : qsTr("Права")
        onAccepted: page.tell(page.card.grant(ik, canWrite.checked, canAdmit.checked, canEvict.checked,
            canEdit.checked, Date.now() + termDays * 86400000))

        Flickable {
            anchors.fill: parent
            implicitHeight: rightsForm.implicitHeight
            contentHeight: rightsForm.implicitHeight
            clip: true

            ColumnLayout {
                id: rightsForm

                width: parent.width
                spacing: 2

                CheckBox { id: canWrite; text: qsTr("Писать") }
                CheckBox { id: canAdmit; text: qsTr("Впускать читателей") }
                // При выдаче права «впускать» — слова ядра.
                Note {
                    Layout.leftMargin: 44
                    visible: canAdmit.checked
                    text: page.channels.admitterGrantNotice
                    opacity: 1
                }
                CheckBox { id: canEvict; text: qsTr("Исключать") }
                CheckBox { id: canEdit; text: qsTr("Править представление") }
                Note {
                    visible: !canWrite.checked && !canAdmit.checked && !canEvict.checked && !canEdit.checked
                    text: qsTr("Ничего: право снимается")
                }

                Label {
                    Layout.topMargin: 8
                    text: qsTr("На какой срок")
                    font.bold: true
                }
                RowLayout {
                    Repeater {
                        model: [
                            { days: 30, name: qsTr("Месяц") },
                            { days: 91, name: qsTr("Три месяца") },
                            { days: 365, name: qsTr("Год") }
                        ]

                        delegate: RadioButton {
                            required property var modelData

                            text: modelData.name
                            checked: rights.termDays === modelData.days
                            onClicked: rights.termDays = modelData.days
                        }
                    }
                }
                Note {
                    text: qsTr("Срок обязателен: непродлённое право истекает само, а право без срока означало бы отзыв — в рое он не работает.")
                }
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
                text: qsTr("Сохранить")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }

    Dialog {
        id: pow

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 440)
        modal: true
        title: qsTr("Цена слова")
        onAboutToShow: bits.text = page.card.powBits
        onAccepted: page.tell(page.card.applyPow(Number(bits.text)))

        ColumnLayout {
            anchors.fill: parent
            spacing: 8

            Field {
                id: bits
                Layout.fillWidth: true
                placeholderText: qsTr("Бит")
                inputMethodHints: Qt.ImhDigitsOnly
                validator: IntValidator { bottom: 0; top: 64 }
            }
            Note {
                text: qsTr("Работа поднимает пол против тривиального флуда; против видеокарты не работает, телефон наказывает всерьёз (§11). Это фильтр первого уровня, а не защита.")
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
                enabled: bits.acceptableInput
                text: qsTr("Сохранить")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }
}
