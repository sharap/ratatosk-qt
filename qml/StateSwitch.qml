import QtQuick
import QtQuick.Controls.Material

// Выключатель, который показывает состояние, а не последнее касание.
//
// У обычного Switch привязка `checked` рвётся первым же касанием: дальше он
// помнит только то, что с ним сделал палец. Включение с подтверждением
// (окно с предупреждением, отказ ядра, команда, исполняемая не сразу)
// оставляло его навсегда в неверном положении.
//
// Здесь касание только просит (`asked`), а положение всегда берётся из `on`.
Switch {
    id: control

    property bool on: false
    signal asked(bool want)

    checked: on
    onOnChanged: checked = on
    onToggled: {
        const want = checked
        checked = Qt.binding(() => control.on)
        asked(want)
    }
}
