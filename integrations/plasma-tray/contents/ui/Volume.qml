import QtQuick
import QtQuick.Layouts
import "../look"

// The master volume of the tray: the mute button and the slider. While either has the focus, from a
// click or the keyboard, the two sit in one lit pill, as in the app, which stands for their focus rings. The wheel moves it by
// the same step as the arrows while the pointer is over it; when the panel scrolls, only while it also
// has the focus, so it never steals the panel's scroll from a pointer passing over it.
Item {
    id: volume

    property bool muted: false
    property alias value: level.value
    property alias pressed: level.pressed
    property alias level: level
    property alias speaker: speaker
    readonly property bool lit: level.activeFocus || speaker.activeFocus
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
    implicitHeight: Look.controlHeight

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
            wheelEnabled: activeFocus || !volume.scrolled
            Accessible.name: i18n("Master volume")
            onMoved: volume.moved()
        }
    }
}
