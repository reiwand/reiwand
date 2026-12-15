import QtQuick
import QtQuick.Layouts
import QtQuick.Controls.impl
import io.github.reiwand.app

Item {
    id: option

    property string text
    property string icon
    property string note
    property string tone
    property bool off: false
    property bool lit: false
    property string plan
    property bool current: false
    property bool picking: false
    property real size: Look.tBody
    property int high: Look.optionHeight
    readonly property bool hovered: hover.hovered
    readonly property bool solid: lit && !off && !picking
    readonly property color ink: off ? Look.mistLow : Tone.of(tone, solid, solid ? Look.night : Look.frost)

    signal clicked
    signal pointed

    implicitHeight: high
    Accessible.role: Accessible.MenuItem
    Accessible.name: note !== "" ? text + ", " + note : text
    Accessible.focused: lit
    Accessible.checked: current

    HoverHandler {
        id: hover

        onHoveredChanged: hovered && !option.off && option.picking && option.pointed()
    }

    TapHandler {
        enabled: !option.off
        onTapped: option.clicked()
    }

    Rectangle {
        anchors.fill: parent
        radius: Look.radiusSmall
        color: option.solid ? Look.frost : option.lit && !option.off || option.hovered && !option.off && !option.picking ? Look.nightHigh : "transparent"
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: Look.e3
        anchors.rightMargin: Look.e3
        spacing: Look.e3

        IconImage {
            visible: option.icon !== ""
            name: option.icon
            sourceSize: Qt.size(Look.icon, Look.icon)
            color: option.off ? Look.mistLow : option.lit ? option.ink : Tone.of(option.tone, false, Look.mist)
        }

        SceneBlueprint {
            visible: option.plan !== ""
            implicitWidth: DeskLook.planMenuWidth
            implicitHeight: DeskLook.planMenuHeight
            root: option.plan
            ink: option.solid ? Look.night : option.lit || option.current ? Look.frost : Look.mist
        }

        Text {
            Layout.fillWidth: true
            Layout.minimumWidth: Math.min(implicitWidth, option.width / 2)
            text: option.text
            elide: Text.ElideRight
            font.family: Look.textFont
            font.pixelSize: option.size
            font.weight: option.lit && !option.off || option.current && !option.picking ? Font.DemiBold : Font.Normal
            color: option.ink
        }

        Text {
            visible: option.note !== ""
            Layout.maximumWidth: implicitWidth
            text: option.note
            elide: Text.ElideRight
            font.family: Look.textFont
            font.pixelSize: Math.min(Look.tFoot, option.size)
            color: option.off ? Look.mistLow : option.solid ? Look.night : Look.mist
        }

        IconImage {
            visible: option.current && option.picking
            name: "check-bold"
            sourceSize: Qt.size(Look.icon, Look.icon)
            color: Look.frost
            Accessible.ignored: true
        }
    }
}
