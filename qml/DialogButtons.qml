import QtQuick

// Низ диалога для узкого экрана: кнопки прижаты вправо, а не помещающиеся
// в строку переносятся на следующую. У DialogButtonBox третья кнопка
// на телефоне уезжала за край окна.
//
// Первая описанная кнопка встаёт правее всех — главную пишут первой.
Item {
    default property alias buttons: flow.data

    implicitHeight: flow.implicitHeight + 16

    Flow {
        id: flow

        anchors.left: parent.left
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        anchors.leftMargin: 8
        anchors.rightMargin: 8
        layoutDirection: Qt.RightToLeft
        spacing: 4
    }
}
