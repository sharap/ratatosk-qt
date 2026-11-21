import QtQuick
import QtQuick.Controls.Material
import QtTest
import "../qml"

Item {
    width: 200; height: 100

    property bool truth: false
    property var asks: []

    StateSwitch {
        id: control
        on: parent.truth
        onAsked: want => parent.asks.push(want)
    }
    TestCase {
        name: "StateSwitch"; when: windowShown

        function test_shows_state_not_the_last_touch() {
            // Касание только просит: положение прежнее, пока состояние не сменилось.
            mouseClick(control)
            compare(asks, [true])
            verify(!control.checked, "до ответа — прежнее положение")
            truth = true
            verify(control.checked, "состояние сменилось — выключатель за ним")
            // И после касаний привязка жива: обычный Switch её тут уже потерял бы.
            mouseClick(control)
            compare(asks, [true, false])
            verify(control.checked)
            truth = false
            verify(!control.checked)
            truth = true
            verify(control.checked)
        }
    }
}
