import QtQuick
import QtQuick.Controls.Material
import QtTest
import "../qml"

Item {
    width: 400; height: 300
    TextArea {
        id: input
        y: 150; width: 400
        text: "привет большой мир"
        persistentSelection: true
        TextTools { id: tools; edit: input }
    }
    Button { id: other; text: "x" }
    TestCase {
        name: "Touch"; when: windowShown
        function test_1_tap() {
            other.forceActiveFocus()
            const t = touchEvent(input)
            t.press(0, input, 100, 20).commit(); wait(50); t.release(0, input, 100, 20).commit(); wait(50)
            verify(input.activeFocus, "фокус после касания")
            verify(input.cursorPosition > 3, "курсор " + input.cursorPosition)
            compare(input.selectedText, "")
        }
        function test_2_long() {
            const t = touchEvent(input)
            t.press(0, input, 100, 20).commit(); wait(1200); t.release(0, input, 100, 20).commit(); wait(100)
            compare(input.selectedText, "большой")
            verify(tools.handles)
            verify(input.activeFocus, "фокус остался у поля при открытой панели")
            // ручка конца: тянем вправо
            const r = input.positionToRectangle(input.selectionEnd)
            const hx = r.x + 8, hy = r.y + r.height + 10
            t.press(0, input, hx, hy).commit(); wait(50)
            t.move(0, input, hx + 30, hy).commit(); wait(50)
            t.move(0, input, 395, hy).commit(); wait(50)
            t.release(0, input, 395, hy).commit(); wait(100)
            compare(input.selectedText, "большой мир")
            // касание снимает выделение
            t.press(0, input, 20, 20).commit(); wait(50); t.release(0, input, 20, 20).commit(); wait(50)
            compare(input.selectedText, "")
            verify(!tools.handles)
        }
    }
}
