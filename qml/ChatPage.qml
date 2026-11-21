import QtQuick
import QtQuick.Controls.Material
import QtQuick.Layouts
import chat.ratatosk.qt

Page {
    id: page

    property alias model: list.model
    property alias view: list
    property bool showBack: false
    signal back()

    readonly property bool open: model !== null && model.chatId !== ""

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
            Label {
                Layout.fillWidth: true
                text: page.title
                font.pixelSize: 18
                elide: Text.ElideRight
            }
        }
    }

    Label {
        anchors.centerIn: parent
        visible: !page.open
        opacity: 0.6
        text: "Выберите чат"
    }

    ListView {
        id: list

        anchors.fill: parent
        anchors.margins: 8
        visible: page.open
        clip: true
        spacing: 6

        // Новое сообщение доводит список до конца, только если человек
        // и так стоял внизу: читающего историю вниз не дёргает.
        property bool pinned: true
        onMovementEnded: pinned = atYEnd
        onCountChanged: if (pinned) Qt.callLater(positionViewAtEnd)
        onHeightChanged: if (pinned) Qt.callLater(positionViewAtEnd)
        onModelChanged: pinned = true

        Connections {
            target: page.model
            function onChatIdChanged() {
                list.pinned = true
                Qt.callLater(list.positionViewAtEnd)
            }
        }

        ScrollBar.vertical: ScrollBar {}

        // Касание переписки уводит фокус из поля ввода, а с ним клавиатуру.
        TapHandler {
            acceptedDevices: PointerDevice.TouchScreen
            onTapped: page.forceActiveFocus()
        }

        delegate: Item {
            id: row

            required property string body
            required property bool mine
            required property string author
            required property double wallMs
            required property string status
            required property bool edited

            width: ListView.view.width
            height: bubble.height

            Rectangle {
                id: bubble

                readonly property int limit: Math.min(row.width * 0.8, 560)

                anchors.right: row.mine ? parent.right : undefined
                anchors.left: row.mine ? undefined : parent.left
                width: Math.min(limit, Math.ceil(Math.max(content.implicitWidth, meta.implicitWidth)) + 26)
                height: column.implicitHeight + 16
                radius: 14
                color: row.mine
                    ? Qt.alpha(Material.accent, 0.25)
                    : Qt.alpha(Material.foreground, 0.08)

                // Долгое нажатие (или правая кнопка) — скопировать сообщение.
                TapHandler {
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onLongPressed: copyBar.offer(bubble, row.body)
                    onTapped: (point, button) => {
                        if (button === Qt.RightButton)
                            copyBar.offer(bubble, row.body)
                    }
                }

                ColumnLayout {
                    id: column

                    anchors.fill: parent
                    anchors.margins: 8
                    anchors.leftMargin: 12
                    anchors.rightMargin: 12
                    spacing: 2

                    Label {
                        Layout.fillWidth: true
                        visible: !row.mine && row.author !== ""
                        text: row.author
                        color: Material.accent
                        font.pixelSize: 12
                        elide: Text.ElideRight
                    }
                    // Текст сообщения — чужие данные. Только простой текст:
                    // разметка Qt умеет картинки по ссылке, а это запрос
                    // в сеть без ведома человека.
                    Label {
                        id: content

                        Layout.fillWidth: true
                        text: row.body
                        textFormat: Text.PlainText
                        wrapMode: Text.Wrap
                        font.pixelSize: 15
                    }
                    Label {
                        id: meta

                        Layout.alignment: Qt.AlignRight
                        text: (row.edited ? "изменено  " : "")
                            + Qt.formatTime(new Date(row.wallMs), "hh:mm")
                            + (row.mine ? "  " + page.statusMark(row.status) : "")
                        opacity: 0.6
                        font.pixelSize: 11
                    }
                }
            }
        }
    }

    TextEdit {
        id: clipboard
        visible: false
    }
    Popup {
        id: copyBar

        property string body: ""

        function offer(bubble, text) {
            body = text
            const at = bubble.mapToItem(page, 0, 0)
            x = Math.max(0, Math.min(at.x, page.width - implicitWidth))
            y = at.y - implicitHeight
            open()
        }

        padding: 2
        margins: 4
        focus: false

        contentItem: ToolButton {
            text: "Копировать"
            focusPolicy: Qt.NoFocus
            font.pixelSize: 14
            onClicked: {
                clipboard.text = copyBar.body
                clipboard.selectAll()
                clipboard.copy()
                copyBar.close()
            }
        }
    }

    footer: ToolBar {
        visible: page.open
        Material.background: Material.backgroundColor

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            Label {
                id: refusal

                Layout.fillWidth: true
                Layout.leftMargin: 12
                visible: text !== ""
                wrapMode: Text.Wrap
                color: Material.color(Material.Red)
            }
            RowLayout {
                Layout.fillWidth: true
                Layout.leftMargin: 8
                Layout.rightMargin: 4

                TextArea {
                    id: input

                    Layout.fillWidth: true
                    placeholderText: "Сообщение"
                    wrapMode: TextEdit.Wrap
                    selectByMouse: true
                    persistentSelection: true

                    TextTools { edit: input }

                    // Enter отправляет, Shift+Enter переносит строку.
                    Keys.onPressed: event => {
                        const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter
                        if (enter && !(event.modifiers & Qt.ShiftModifier)) {
                            event.accepted = true
                            send.clicked()
                        }
                    }
                }
                ToolButton {
                    id: send

                    text: "➤"
                    font.pixelSize: 20
                    enabled: input.text.trim() !== ""
                    onClicked: {
                        if (input.text.trim() === "")
                            return
                        refusal.text = page.model.send(input.text)
                        if (refusal.text === "") {
                            list.pinned = true
                            input.clear()
                        }
                    }
                }
            }
        }
    }
}
