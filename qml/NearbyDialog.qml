import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Подбор узлов меша или реле nostr «поближе» — как помощник в приложении
// для Android. Список приносится во время работы и ничего не включает:
// отмечает и включает человек, прочитав, чем за это платят.
Dialog {
    id: dialog

    required property Nearby nearby
    required property Mesh mesh
    required property Nostr nostr
    required property Transports transports
    // peers — узлы меша, relays — реле nostr.
    property string kind: "peers"
    readonly property bool peers: kind === "peers"
    readonly property string stage: peers ? nearby.peersState : nearby.relaysState
    // Что отмечено: адрес → да/нет.
    property var marked: ({})

    signal told(string text)

    function start(kind) {
        dialog.kind = kind
        dialog.marked = {}
        nearby.forget()
        open()
        // Узлы ищем сразу; про реле сначала говорим, чем платят за вопрос.
        if (kind === "peers")
            nearby.lookPeers()
    }

    // Уже назначенное второй раз не предлагается.
    // Адрес без хвостовой черты: наблюдатель пишет реле с ней, настройки — без.
    function bare(address) {
        return address.replace(/\/+$/, "")
    }
    readonly property var existing: (peers ? mesh.peers : nostr.relays).split("\n").filter(line => line !== "")
    readonly property var existingBare: existing.map(bare)
    readonly property var found: (peers ? nearby.peersFound : nearby.relaysFound).split("\n").filter(line => line !== "")
    readonly property var chosen: found.map(line => line.split("\t")[0])
        .filter(address => marked[address] === true && existingBare.indexOf(bare(address)) < 0)
    // Tor включён: и поход за реле, и их проверка идут через него.
    readonly property bool throughTor: !peers && transports.torEnabled
    // И сами сообщения пойдут на реле через Tor: тогда «поближе» ничего
    // не значит — реле видит выход Tor, а не вас, и путь до него один
    // и тот же, где бы оно ни стояло.
    readonly property bool hidden: throughTor && !nostr.direct
    function askRelays() {
        // Через Tor свою страну не называем вовсе: незачем.
        if (hidden)
            nearby.lookRelaysIn("")
        else
            nearby.lookRelays()
    }
    // Tor выключен — реле придётся спрашивать напрямую.
    readonly property bool goesDirect: !peers && !transports.torEnabled && !nostr.direct

    function mark(address, on) {
        const next = Object.assign({}, marked)
        next[address] = on
        marked = next
    }
    // Предложение: у узлов — что выбрало ядро приложения (разные владельцы),
    // у реле — три ближних, они уже расставлены по замеру.
    function suggest() {
        const next = {}
        const picks = peers ? nearby.peersPicked.split("\n") : found.slice(0, 3).map(line => line.split("\t")[0])
        for (const address of picks)
            if (address !== "")
                next[address] = true
        marked = next
    }
    function apply() {
        const lines = existing.concat(chosen).join("\n")
        let refusal = peers ? mesh.applyPeers(lines) : nostr.applyRelays(lines)
        // Сначала адреса, потом ступень: без них она честно не работает,
        // и показывать человеку такую секунду незачем.
        if (refusal === "" && peers && mesh.mode !== "embedded")
            refusal = mesh.switchMode("embedded")
        if (refusal === "" && goesDirect)
            refusal = nostr.switchDirect(true)
        if (refusal === "" && !peers && !nostr.enabled)
            refusal = nostr.switchOn(true)
        transports.refresh()
        if (refusal !== "")
            return told(refusal)
        told(peers ? qsTr("Узлы добавлены") : qsTr("Реле добавлены"))
        close()
    }

    onStageChanged: if (stage === "found") suggest()
    onClosed: nearby.forget()

    parent: T.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(parent.width - 32, 520)
    height: Math.min(parent.height - 32, implicitHeight)
    modal: true
    title: peers ? qsTr("Узлы меша поближе") : hidden ? qsTr("Подбор реле") : qsTr("Реле поближе")

    contentItem: Flickable {
        clip: true
        contentHeight: body.implicitHeight
        implicitHeight: body.implicitHeight
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar {}

        ColumnLayout {
            id: body

            width: parent.width
            spacing: 10

            component Note: Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                font.pixelSize: 13
                opacity: 0.8
            }

            // --- Реле: цена вопроса — до него ---------------------------------
            Note {
                visible: !dialog.peers && dialog.stage === "idle"
                text: qsTr("Зашитого списка реле у нас нет и не будет: реле видит, кто с кем переписывается, и выбирать его за вас мы не станем. Можно спросить, какие реле поближе, — и выбрать самому.")
                opacity: 1
            }
            Note {
                visible: !dialog.peers && dialog.stage === "idle"
                text: dialog.nearby.relayNotice
            }
            // Tor меняет и срок, и смысл подбора — сказать до нажатия.
            Note {
                visible: dialog.throughTor && (dialog.stage === "idle" || dialog.stage === "refused")
                opacity: 1
                text: (dialog.hidden
                    ? qsTr("Tor включён, и на реле вы будете ходить через него. Реле увидит выход Tor, а не ваш адрес, поэтому выбирать реле в своей стране незачем — ищем где угодно.")
                    : qsTr("Tor включён: вопрос про реле и проверка каждого идут через него."))
                    + " " + qsTr("Через Tor это заметно дольше, и часть реле не успевает ответить в срок — подборка может выйти короткой или пустой. Тогда повторите или назовите реле сами в «Изменить реле».")
            }

            // --- Идёт поход -----------------------------------------------------
            RowLayout {
                Layout.fillWidth: true
                visible: dialog.stage === "looking" || dialog.stage === "wider"
                spacing: 12

                BusyIndicator {
                    running: parent.visible
                    implicitWidth: 32
                    implicitHeight: 32
                }
                Note {
                    opacity: 1
                    text: dialog.peers ? qsTr("Идём за списком — это не быстро")
                        : dialog.stage === "wider" ? qsTr("В ваших краях годных не нашлось — ищем шире…")
                            : dialog.throughTor ? qsTr("Спрашиваем про реле и проверяем каждое через Tor — это может занять минуту и больше…")
                                : qsTr("Спрашиваем про реле и проверяем каждое…")
                }
            }

            // --- Отказ — словами ядра ------------------------------------------
            Note {
                visible: dialog.stage === "refused"
                text: dialog.peers ? dialog.nearby.peersRefusal : dialog.nearby.relaysRefusal
                color: Material.color(Material.Orange)
                opacity: 1
            }

            // --- Узлы: страну выбирает человек ---------------------------------
            ColumnLayout {
                Layout.fillWidth: true
                visible: dialog.peers && (dialog.stage === "pick" || dialog.stage === "refused")
                spacing: 6

                Note {
                    opacity: 1
                    visible: dialog.stage === "pick"
                    text: dialog.nearby.peersRegion === ""
                        ? qsTr("Система не называет страну — выберите область, затем страну.")
                        : qsTr("Выберите страну области %1:").arg(dialog.nearby.peersRegion)
                }
                // Перечень не приехал или страны нет в списке — слова оттуда.
                Note {
                    visible: dialog.stage === "pick" && dialog.nearby.countriesNote !== ""
                    text: dialog.nearby.countriesNote
                    color: Material.color(Material.Orange)
                    opacity: 1
                }
                ComboBox {
                    id: regionBox

                    Layout.fillWidth: true
                    // Первой строкой — приглашение: иначе первая область
                    // выглядела бы выбранной, а стран под ней нет.
                    readonly property var names: dialog.nearby.regions.split("\n").filter(line => line !== "")
                    readonly property string region: currentIndex > 0 ? currentText : ""

                    model: [qsTr("Область…")].concat(names)
                    // Область, в которой уже искали, — выбрана.
                    currentIndex: Math.max(0, names.indexOf(dialog.nearby.peersRegion) + 1)
                    onActivated: {
                        if (region !== "")
                            dialog.nearby.listCountries(region)
                    }
                }
                Flow {
                    Layout.fillWidth: true
                    spacing: 4

                    Repeater {
                        model: dialog.nearby.countries.split("\n").filter(line => line !== "")

                        delegate: Button {
                            required property string modelData

                            flat: true
                            padding: 6
                            text: modelData
                            onClicked: dialog.nearby.lookIn(dialog.nearby.peersRegion, modelData)
                        }
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: dialog.nearby.peersRegion !== ""
                    spacing: 8

                    TextField {
                        id: countryField

                        Layout.fillWidth: true
                        placeholderText: qsTr("Или имя страны: germany")
                        inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
                        onAccepted: if (text.trim() !== "") dialog.nearby.lookIn(dialog.nearby.peersRegion, text)
                    }
                    Button {
                        flat: true
                        enabled: countryField.text.trim() !== ""
                        text: qsTr("Принести")
                        onClicked: dialog.nearby.lookIn(dialog.nearby.peersRegion, countryField.text)
                    }
                }
            }

            // --- Реле: не нашлось — область называет человек -------------------
            ColumnLayout {
                Layout.fillWidth: true
                visible: !dialog.peers && dialog.stage === "refused"
                spacing: 6

                Note {
                    opacity: 1
                    visible: !dialog.hidden
                    text: qsTr("Можно поискать в другой части света: страна берётся из языка системы и может не совпадать с тем, где вы сейчас.")
                }
                Flow {
                    Layout.fillWidth: true
                    spacing: 4

                    Repeater {
                        model: dialog.nearby.regions.split("\n").filter(line => line !== "")

                        delegate: Button {
                            required property string modelData

                            flat: true
                            padding: 6
                            text: modelData
                            onClicked: dialog.nearby.lookRelaysIn(modelData)
                        }
                    }
                    Button {
                        flat: true
                        padding: 6
                        text: qsTr("где угодно")
                        onClicked: dialog.nearby.lookRelaysIn("")
                    }
                }
            }

            // --- Найдено: список с галочками -----------------------------------
            Note {
                visible: dialog.stage === "found"
                opacity: 1
                text: dialog.peers
                    ? qsTr("Узлы в %1. Отмечены до трёх разных владельцев — этого хватает.").arg(dialog.nearby.peersCountry)
                    : dialog.hidden ? qsTr("Реле, ответившие через Tor; быстрые первыми:")
                        : qsTr("Реле поближе, ближние первыми:")
            }
            Repeater {
                model: dialog.stage === "found" ? dialog.found : []

                delegate: CheckBox {
                    id: line

                    required property string modelData
                    readonly property var parts: modelData.split("\t")
                    readonly property bool already: dialog.existingBare.indexOf(dialog.bare(parts[0])) >= 0

                    Layout.fillWidth: true
                    enabled: !already
                    checked: already || dialog.marked[parts[0]] === true
                    onToggled: dialog.mark(parts[0], checked)
                    text: parts[0]
                        + (already ? " · " + qsTr("уже назначен") : "")
                        + (!dialog.peers && parts[1] !== "" ? " · " + qsTr("%1 мс").arg(parts[1]) : "")
                        + (!dialog.peers && parts[2] ? " · " + parts[2] : "")

                    contentItem: Label {
                        leftPadding: line.indicator.width + line.spacing
                        text: line.text
                        textFormat: Text.PlainText
                        font.pixelSize: 13
                        wrapMode: Text.WrapAnywhere
                        verticalAlignment: Text.AlignVCenter
                    }
                }
            }
            Note {
                visible: dialog.stage === "found"
                text: dialog.peers
                    ? qsTr("Список — предложение: пока вы не выбрали, ничего не включается. Задержка видна после включения узла: до соединения её нечем измерить.")
                    : (dialog.throughTor ? qsTr("Время мерилось через Tor: это длина пути через него, а не близость реле.") + " " : "")
                        + qsTr("Время — это ответ вашему устройству: каждое реле мы спросили сами. Они отвечают и не просят ни входа, ни денег. Возьмёт ли реле ваши сообщения, честно покажет первая отправка — если нет, оно само погаснет в списке.")
            }

            // --- Цена включения — до нажатия, словами ядра ---------------------
            Note {
                visible: dialog.stage === "found" && dialog.peers && dialog.mesh.mode === "off"
                text: dialog.mesh.warning
            }
            Note {
                visible: dialog.stage === "found" && dialog.peers && dialog.mesh.mode !== "embedded"
                text: dialog.mesh.nodeNotice
            }
            Note {
                visible: dialog.stage === "found" && !dialog.peers && !dialog.nostr.enabled
                text: dialog.nostr.warning
            }
            Note {
                visible: dialog.stage === "found" && !dialog.peers && !dialog.nostr.enabled
                text: dialog.nostr.noFilesNotice
            }
            Note {
                visible: dialog.stage === "found" && dialog.goesDirect
                text: qsTr("Tor выключен, поэтому реле будут спрашиваться напрямую.") + " " + dialog.nostr.directWarning
                color: Material.color(Material.Orange)
                opacity: 1
            }
        }
    }

    footer: DialogButtons {
        Button {
            flat: true
            visible: dialog.stage === "found"
            enabled: dialog.chosen.length > 0
            text: dialog.peers
                ? (dialog.mesh.mode === "embedded" ? qsTr("Добавить: %1").arg(dialog.chosen.length) : qsTr("Включить меш с этими узлами"))
                : (dialog.nostr.enabled ? qsTr("Добавить: %1").arg(dialog.chosen.length) : qsTr("Включить nostr с этими реле"))
            onClicked: dialog.apply()
        }
        Button {
            flat: true
            visible: !dialog.peers && (dialog.stage === "idle" || dialog.stage === "refused")
            text: dialog.stage === "idle" ? qsTr("Спросить") : qsTr("Повторить")
            onClicked: dialog.askRelays()
        }
        Button {
            flat: true
            visible: dialog.peers && dialog.stage === "found"
            text: qsTr("Другая страна")
            onClicked: dialog.nearby.listCountries(dialog.nearby.peersRegion)
        }
        Button {
            flat: true
            text: qsTr("Закрыть")
            onClicked: dialog.reject()
        }
    }
}
