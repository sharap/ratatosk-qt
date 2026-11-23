import QtQuick
import QtQuick.Controls.Material

// Работа с текстом под палец: касание ставит курсор и зовёт клавиатуру,
// долгое нажатие выделяет слово и показывает ручки с панелью буфера обмена.
// Ставится внутрь поля: TextArea { TextTools { edit: parent } }.
// Мышь сюда не попадает — у неё своё выделение и своё меню.
Item {
    id: tools

    required property Item edit
    readonly property bool selected: edit.selectionStart !== edit.selectionEnd
    property bool handles: false

    anchors.fill: parent
    onSelectedChanged: if (!selected) handles = false

    function showBar() {
        bar.from = edit.positionToRectangle(edit.selectionStart)
        bar.open()
    }

    TapHandler {
        acceptedDevices: PointerDevice.TouchScreen
        // Касание забираем целиком: иначе поле само переставит курсор,
        // когда палец поднимется после долгого нажатия, и снимет выделение.
        gesturePolicy: TapHandler.WithinBounds

        onTapped: point => {
            bar.close()
            tools.edit.forceActiveFocus()
            tools.edit.cursorPosition = tools.edit.positionAt(point.position.x, point.position.y)
            if (!tools.edit.readOnly) {
                Qt.inputMethod.show()
                // Спрятанную человеком клавиатуру Phosh сам не вернёт.
                const window = tools.Window.window
                if (window && window.keyboard)
                    window.keyboard(true)
            }
        }
        onLongPressed: {
            tools.edit.forceActiveFocus()
            tools.edit.cursorPosition = tools.edit.positionAt(point.position.x, point.position.y)
            if (tools.edit.length > 0)
                tools.edit.selectWord()
            tools.handles = true
            tools.showBar()
        }
    }

    component Handle: Rectangle {
        id: handle

        required property bool leading
        property int fixed: 0
        readonly property rect at: {
            tools.edit.width
            tools.edit.contentHeight
            return tools.edit.positionToRectangle(leading ? tools.edit.selectionStart : tools.edit.selectionEnd)
        }

        visible: tools.handles && tools.selected
        x: leading ? at.x - width : at.x
        y: at.y + at.height
        z: 10
        width: 22
        height: 22
        radius: 11
        color: Material.accent

        // Острый угол смотрит на край выделения. Отдельным квадратом, а не
        // радиусом угла: радиусы по углам появились только в Qt 6.7.
        Rectangle {
            x: handle.leading ? parent.width - width : 0
            width: 11
            height: 11
            color: parent.color
        }

        // Не MouseArea: до неё касание не дойдёт — мышь из касания делается,
        // только если его никто не взял, а его берёт TapHandler поля.
        MultiPointTouchArea {
            anchors.fill: parent
            anchors.margins: -12
            maximumTouchPoints: 1

            // Палец лежит на ручке под строкой, а выделять надо строку:
            // запоминаем, насколько касание отстоит от края выделения.
            property point lag

            onPressed: points => {
                handle.fixed = handle.leading ? tools.edit.selectionEnd : tools.edit.selectionStart
                const p = mapToItem(tools.edit, points[0].x, points[0].y)
                lag = Qt.point(p.x - handle.at.x, p.y - handle.at.y - handle.at.height / 2)
                bar.close()
            }
            onUpdated: points => {
                const p = mapToItem(tools.edit, points[0].x, points[0].y)
                const to = tools.edit.positionAt(p.x - lag.x, p.y - lag.y)
                tools.edit.select(handle.fixed, handle.leading
                    ? Math.min(to, handle.fixed - 1)
                    : Math.max(to, handle.fixed + 1))
            }
            onReleased: tools.showBar()
        }
    }

    Handle { leading: true }
    Handle { leading: false }

    // Не Menu: меню забирает фокус, а с ним уходят клавиатура и выделение.
    Popup {
        id: bar

        // Привязкой, а не разовым расчётом: до первого показа у панели
        // нет размера, и она села бы прямо на ручки.
        property rect from
        x: Math.max(0, Math.min(from.x, tools.width - width))
        y: from.y - height - 8

        padding: 2
        margins: 4
        focus: false
        closePolicy: Popup.CloseOnPressOutside | Popup.CloseOnEscape

        component Act: ToolButton {
            focusPolicy: Qt.NoFocus
            font.pixelSize: 14
        }

        contentItem: Row {
            Act {
                text: "Вырезать"
                visible: tools.selected && !tools.edit.readOnly
                onClicked: {
                    tools.edit.cut()
                    bar.close()
                }
            }
            Act {
                text: "Копировать"
                visible: tools.selected
                onClicked: {
                    tools.edit.copy()
                    tools.edit.deselect()
                    bar.close()
                }
            }
            Act {
                text: "Вставить"
                visible: tools.edit.canPaste
                onClicked: {
                    tools.edit.paste()
                    bar.close()
                }
            }
            Act {
                text: "Выделить всё"
                visible: tools.edit.length > 0
                    && tools.edit.selectionEnd - tools.edit.selectionStart < tools.edit.length
                onClicked: {
                    tools.edit.selectAll()
                    tools.handles = true
                    tools.showBar()
                }
            }
        }
    }
}
