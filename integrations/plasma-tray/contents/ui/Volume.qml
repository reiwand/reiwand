import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import "../look"

Item {
    id: volume

    property bool muted: false
    property bool off: false
    property string reason: ""
    property alias value: level.value
    property alias pressed: level.pressed
    property alias level: level
    property alias speaker: speaker
    readonly property bool lit: hover.hovered && !off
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

    QQC2.ToolTip.visible: hover.hovered && off && reason !== ""
    QQC2.ToolTip.delay: 600
    QQC2.ToolTip.text: reason
    Accessible.description: off ? reason : ""

    HoverHandler {
        id: hover
    }

    WheelHandler {
        target: null
        enabled: !volume.off
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: event => {
            const delta = event.angleDelta.y !== 0 ? event.angleDelta.y : -event.angleDelta.x;
            volume.turn(event.inverted ? -delta : delta);
            event.accepted = true;
        }
    }

    Rectangle {
        id: pill

        readonly property int pad: Look.e2

        anchors.fill: parent
        anchors.margins: Look.e1
        visible: volume.lit
        radius: height / 2
        color: Qt.rgba(Look.frost.r, Look.frost.g, Look.frost.b, 0.1)
        border.width: Look.ring
        border.color: Look.night
    }

    RowLayout {
        id: row

        x: pill.pad
        opacity: volume.off ? 0.4 : 1
        enabled: !volume.off
        height: parent.height
        spacing: 0

        Command {
            id: speaker

            Layout.fillHeight: true
            quiet: true
            glyph: volume.muted ? "speaker-slash" : "speaker-high"
            text: ""
            Accessible.name: volume.muted ? i18n("Unmute everything") : i18n("Mute everything")
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: 600
            QQC2.ToolTip.text: volume.muted ? i18n("Unmute everything") : i18n("Mute everything")
            onClicked: volume.speakerClicked()
        }

        Level {
            id: level

            Layout.preferredWidth: 84
            Layout.rightMargin: Look.e1
            from: 0
            to: 1
            wheelEnabled: false
            Accessible.name: i18n("Master volume")
            onMoved: volume.moved()
        }
    }
}
