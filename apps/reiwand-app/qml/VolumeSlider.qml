import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

// Every volume slider of the app: an optional speaker button and the slider. While either has the
// focus, from a click or the keyboard, the two sit in one lit pill, which stands for the focus ring of both. The wheel moves
// it by the same step as the arrows while the pointer is over it; on a page that scrolls, only while it
// also has the focus, so it never steals the page's scroll from a pointer passing over it.
Item {
    id: volume

    property string speaker: ""
    property string speakerText: ""
    property string speakerTip: speakerText
    property var editor: null
    property alias from: level.from
    property alias to: level.to
    property alias stepSize: level.stepSize
    property alias value: level.value
    property alias pressed: level.pressed
    property alias slider: level
    property real railWidth: 0 // 0: the style's own width
    property string name: ""
    readonly property bool lit: level.activeFocus || button.activeFocus
    readonly property alias pill: pill
    readonly property Flickable scroller: {
        for (let up = volume.parent; up; up = up.parent)
            if (up instanceof Flickable)
                return up;
        return null;
    }
    readonly property bool scrolled: !!scroller && scroller.interactive && (scroller.contentHeight > scroller.height || scroller.contentWidth > scroller.width)

    signal moved
    signal speakerClicked

    implicitWidth: row.implicitWidth + pill.pad * 2
    implicitHeight: Math.max(row.implicitHeight, Look.controlHeight)
    Accessible.role: Accessible.Grouping
    Accessible.name: name

    Rectangle {
        id: pill

        readonly property int pad: Look.e2

        anchors.fill: parent
        anchors.topMargin: Look.line * 2
        anchors.bottomMargin: Look.line * 2
        visible: volume.lit
        radius: height / 2
        color: Qt.rgba(Look.frost.r, Look.frost.g, Look.frost.b, 0.1)
        border.width: Look.ring
        border.color: Look.night
    }

    Row {
        id: row

        x: pill.pad
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.e1

        QQC2.ToolButton {
            id: button

            anchors.verticalCenter: parent.verticalCenter
            visible: volume.speaker !== ""
            icon.name: volume.speaker
            text: volume.speakerText
            display: QQC2.AbstractButton.IconOnly
            Accessible.name: text
            QQC2.ToolTip.text: volume.speakerTip
            QQC2.ToolTip.visible: hovered && volume.speakerTip !== ""
            onClicked: volume.speakerClicked()

            background: Rectangle {
                implicitWidth: Look.toolHeight
                implicitHeight: Look.toolHeight
                radius: Look.radiusSmall
                color: button.down ? Look.night : button.hovered ? Look.nightLine : "transparent"
            }
        }

        SceneSlider {
            id: level

            anchors.verticalCenter: parent.verticalCenter
            editor: volume.editor
            width: volume.railWidth > 0 ? volume.railWidth : implicitWidth
            wheelEnabled: activeFocus || !volume.scrolled
            Accessible.name: volume.name
            onMoved: volume.moved()

            // The pill is the focus ring: the knob's own ring stays off.
            Binding {
                target: level.handle
                property: "lit"
                value: false
            }
        }
    }
}
