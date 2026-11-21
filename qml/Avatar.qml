import QtQuick
import QtQuick.Controls.Material
import QtQuick.Effects

// Лицо: картинка, а без неё — первая буква имени на цветной подложке.
// У группы углы скруглены, а не круг: отличить её можно не читая.
Item {
    id: avatar

    property string source: ""
    property string name: ""
    property bool group: false
    property int size: 44
    // Подложка под букву. На заголовке окна цвет темы слился бы с фоном —
    // там её задают темнее.
    property color backdrop: Material.accent
    readonly property real radius: group ? size * 0.27 : size / 2
    readonly property bool pictured: source !== "" && picture.status === Image.Ready

    implicitWidth: size
    implicitHeight: size

    Rectangle {
        anchors.fill: parent
        visible: !avatar.pictured
        radius: avatar.radius
        color: avatar.backdrop

        Label {
            anchors.centerIn: parent
            text: avatar.name.trim().charAt(0).toUpperCase()
            color: "white"
            font.pixelSize: avatar.size * 0.42
        }
    }

    Image {
        id: picture

        anchors.fill: parent
        visible: false
        source: avatar.source
        // Чужая картинка может быть любого размера: декодируем сразу в нужный.
        sourceSize.width: avatar.size * 2
        sourceSize.height: avatar.size * 2
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        layer.enabled: avatar.pictured
    }
    // Картинка обрезается по форме подложки.
    Item {
        id: shape

        anchors.fill: parent
        visible: false
        layer.enabled: avatar.pictured

        Rectangle {
            anchors.fill: parent
            radius: avatar.radius
        }
    }
    MultiEffect {
        anchors.fill: parent
        visible: avatar.pictured
        source: picture
        maskEnabled: true
        maskSource: shape
    }
}
