import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Завести канал и подписаться на канал по ссылке.
Item {
    id: dialogs

    required property Channels channels
    signal refused(string reason)

    function startCreate() {
        createDialog.open()
    }
    function startSubscribe() {
        subscribeDialog.open()
    }

    component Note: Label {
        Layout.fillWidth: true
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        opacity: 0.7
        font.pixelSize: 12
    }

    // --- Завести ------------------------------------------------------------------

    Dialog {
        id: createDialog

        // Не `open`: так у окна зовётся метод показа, и свойство с тем же
        // именем его заслоняло — окно не открывалось вовсе.
        property bool openKind: true

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 460)
        height: Math.min(parent.height - 32, implicitHeight)
        modal: true
        title: qsTr("Создать канал")
        onAboutToShow: {
            channelTitle.clear()
            openKind = true
        }
        onOpened: channelTitle.forceActiveFocus()

        Flickable {
            anchors.fill: parent
            implicitHeight: createForm.implicitHeight
            contentHeight: createForm.implicitHeight
            clip: true

            ColumnLayout {
                id: createForm

                width: parent.width
                spacing: 6

                Field {
                    id: channelTitle
                    Layout.fillWidth: true
                    placeholderText: qsTr("Название канала")
                    maximumLength: Session.maxGroupTitle
                }
                // Порода задаётся один раз: это разные обещания.
                Label {
                    Layout.topMargin: 8
                    text: qsTr("Порода")
                    font.bold: true
                }
                RadioButton {
                    Layout.fillWidth: true
                    text: qsTr("Открытый: читает любой, кому дали ссылку")
                    checked: createDialog.openKind
                    onClicked: createDialog.openKind = true
                }
                RadioButton {
                    Layout.fillWidth: true
                    text: qsTr("По приглашению: читателей впускаете вы")
                    checked: !createDialog.openKind
                    onClicked: createDialog.openKind = false
                }
                // Слова ядра — до заведения открытого канала.
                Note {
                    visible: createDialog.openKind
                    text: dialogs.channels.openNotice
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
                enabled: channelTitle.text.trim() !== ""
                text: qsTr("Завести")
                onClicked: {
                    const reason = dialogs.channels.create(channelTitle.text, createDialog.openKind)
                    if (reason !== "")
                        dialogs.refused(reason)
                    createDialog.close()
                }
            }
        }
    }

    // --- Подписаться ----------------------------------------------------------------

    Connections {
        target: dialogs.channels
        function onPreviewed(title, open, powBits) {
            subscribeDialog.stage = "seen"
            subscribeDialog.seenTitle = title
            subscribeDialog.seenOpen = open
            subscribeDialog.seenPow = powBits
        }
    }

    Dialog {
        id: subscribeDialog

        // link — ввод ссылки; ask — слова перед предпросмотром; wait — ждём
        // ответа владельца; seen — он рассказал; blind — подписка не глядя.
        property string stage: "link"
        property string seenTitle: ""
        property bool seenOpen: false
        property int seenPow: 0

        function subscribe() {
            const reason = dialogs.channels.subscribe(link.text)
            if (reason !== "")
                dialogs.refused(reason)
            close()
        }

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 480)
        height: Math.min(parent.height - 32, implicitHeight)
        modal: true
        title: qsTr("Подписаться на канал")
        onAboutToShow: {
            stage = "link"
            link.clear()
        }
        onOpened: link.forceActiveFocus()
        // Окно закрыли: опоздавший ответ всплыл бы в следующем — с чужой ссылкой.
        onClosed: dialogs.channels.forgetPreview()

        Flickable {
            anchors.fill: parent
            implicitHeight: subscribeForm.implicitHeight
            contentHeight: subscribeForm.implicitHeight
            clip: true

            ColumnLayout {
                id: subscribeForm

                width: parent.width
                spacing: 8

                Field {
                    id: link
                    Layout.fillWidth: true
                    enabled: subscribeDialog.stage === "link"
                    placeholderText: qsTr("Ссылка на канал")
                    inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
                    onTextEdited: subscribeDialog.stage = "link"
                }
                // Ссылку канала показывают кодом на его странице.
                ScanButton {
                    visible: host !== null && host.scanFile !== undefined && subscribeDialog.stage === "link"
                    onScanned: text => {
                        link.text = text
                        subscribeDialog.stage = "link"
                    }
                }

                // До предпросмотра: владелец узнает, что каналом интересуются.
                Note {
                    visible: subscribeDialog.stage === "ask"
                    text: dialogs.channels.previewNotice
                    opacity: 1
                    font.pixelSize: 14
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: subscribeDialog.stage === "wait"
                    spacing: 12

                    BusyIndicator { Layout.preferredWidth: 32; Layout.preferredHeight: 32 }
                    Note {
                        text: qsTr("Открываем канал…") + "\n" + dialogs.channels.slowPathNotice
                    }
                }

                // Что рассказал документ, подписанный владельцем: ему можно
                // верить, обещанию самой ссылки — нет.
                Label {
                    Layout.fillWidth: true
                    visible: subscribeDialog.stage === "seen"
                    text: subscribeDialog.seenTitle
                    textFormat: Text.PlainText
                    font.pixelSize: 18
                    wrapMode: Text.Wrap
                }
                Note {
                    visible: subscribeDialog.stage === "seen"
                    text: subscribeDialog.seenOpen
                        ? qsTr("Открытый: читает любой, кому дали ссылку")
                        : qsTr("По приглашению: читателей впускает владелец")
                }
                Note {
                    visible: subscribeDialog.stage === "seen" && subscribeDialog.seenPow > 0
                    text: qsTr("Каждое слово стоит работы: %1 бит").arg(subscribeDialog.seenPow)
                }
                Note {
                    visible: subscribeDialog.stage === "seen"
                    text: subscribeDialog.seenOpen ? dialogs.channels.openNotice : dialogs.channels.privateNotice
                    opacity: 1
                }

                // Не глядя породу не узнать — говорим оба предупреждения.
                Label {
                    visible: subscribeDialog.stage === "blind"
                    text: qsTr("Если ссылка на открытый канал:")
                    font.bold: true
                }
                Note {
                    visible: subscribeDialog.stage === "blind"
                    text: dialogs.channels.openNotice
                    opacity: 1
                }
                Label {
                    visible: subscribeDialog.stage === "blind"
                    text: qsTr("Если ссылка по приглашению:")
                    font.bold: true
                }
                Note {
                    visible: subscribeDialog.stage === "blind"
                    text: dialogs.channels.privateNotice
                    opacity: 1
                }
            }
        }

        // Главная кнопка первой: она встаёт справа.
        footer: DialogButtons {
            Button {
                flat: true
                visible: subscribeDialog.stage === "seen" || subscribeDialog.stage === "blind"
                text: qsTr("Подписаться")
                onClicked: subscribeDialog.subscribe()
            }
            Button {
                flat: true
                visible: subscribeDialog.stage === "link" || subscribeDialog.stage === "ask"
                enabled: link.text.trim() !== ""
                text: qsTr("Посмотреть канал")
                onClicked: {
                    if (subscribeDialog.stage === "link")
                        return subscribeDialog.stage = "ask"
                    const reason = dialogs.channels.preview(link.text)
                    if (reason !== "") {
                        dialogs.refused(reason)
                        subscribeDialog.stage = "link"
                    } else {
                        subscribeDialog.stage = "wait"
                    }
                }
            }
            Button {
                flat: true
                // Ответа на предпросмотр может и не быть — это не отказ;
                // подписаться можно и так.
                visible: subscribeDialog.stage === "link" || subscribeDialog.stage === "wait"
                enabled: link.text.trim() !== ""
                text: qsTr("Подписаться, не глядя")
                onClicked: subscribeDialog.stage = "blind"
            }
            Button {
                flat: true
                text: qsTr("Отмена")
                onClicked: subscribeDialog.reject()
            }
        }
    }
}
