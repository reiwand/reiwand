import QtQuick
import QtQuick.Layouts
import "../look"

Item {
    id: volume

    property bool muted: false
    property alias value: level.value
    property alias pressed: level.pressed
    property alias level: level
    property alias speaker: speaker
    readonly property bool lit: hover.hovered || level.visualFocus || speaker.visualFocus
    readonly property alias pill: pill
    property real turned: 0

    function turn(delta) {
        turned += delta;
        for (; Math.abs(turned) >= 120; turned -= Math.sign(turned) * 120)
            turned > 0 ? level.increase() : level.decrease();
        level.moved();
    }

    signal moved
    signal speakerClicked

    implicitWidth: row.implicitWidth + pill.pad * 2
    implicitHeight: Look.controlHeight

    HoverHandler {
        id: hover
    }

    WheelHandler {
        target: null
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: event => {
            const delta = event.angleDelta.y !== 0 ? event.angleDelta.y : -event.angleDelta.x;
            volume.turn(event.inverted ? -delta : delta);
            event.accepted = true;
        }
    }

    Rectangle {
        id: pill

        readonly property int pad: Look.e1

        anchors.fill: parent
        anchors.topMargin: Look.line * 2
        anchors.bottomMargin: Look.line * 2
        visible: volume.lit
        radius: height / 2
        color: Qt.rgba(Look.frost.r, Look.frost.g, Look.frost.b, 0.1)
        border.width: Look.ring
        border.color: Look.night
    }

    RowLayout {
        id: row

        x: pill.pad
        height: parent.height
        spacing: 0

        Command {
            id: speaker

            Layout.fillHeight: true
            quiet: true
            ringed: false
            glyph: volume.muted ? "speaker-slash" : "speaker-high"
            text: ""
            Accessible.name: volume.muted ? i18n("Unmute") : i18n("Mute all")
            onClicked: volume.speakerClicked()
        }

        Level {
            id: level

            Layout.preferredWidth: 84
            ringed: false
            from: 0
            to: 1
            wheelEnabled: false
            Accessible.name: i18n("Master volume")
            onMoved: volume.moved()
        }
    }
}
