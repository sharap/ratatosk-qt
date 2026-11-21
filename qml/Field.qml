import QtQuick
import QtQuick.Controls.Material

// Однострочное поле с выделением и буфером обмена под палец.
TextField {
    id: field

    selectByMouse: true
    persistentSelection: true

    TextTools { edit: field }
}
