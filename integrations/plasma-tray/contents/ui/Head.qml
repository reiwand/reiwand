import QtQuick
import QtQuick.Layouts
import "../look"

ColumnLayout {
    id: head

    required property var daemon
    property string next: ""
    readonly property bool listed: next !== "" && ((current.outputs ?? {})[next] ?? {}).playlist != null
    readonly property var current: daemon.current
    readonly property bool paused: current.paused === true
    readonly property bool muted: current.muted === true
    property alias pause: pausing

    enabled: daemon.pollError === ""
    spacing: Look.e3

    Rectangle {
        Layout.preferredHeight: Look.controlHeight
        Layout.preferredWidth: group.implicitWidth + 2 * Look.line
        radius: Look.radius
        color: "transparent"
        border.width: Look.line
        border.color: Look.nightLine

        Command {
            id: pauseProbe

            visible: false
            quiet: true
            glyph: "pause-fill"
            text: i18n("Pause")
        }

        Command {
            id: resumeProbe

            visible: false
            quiet: true
            glyph: "play-fill"
            text: i18n("Resume")
        }

        RowLayout {
            id: group

            anchors.fill: parent
            anchors.margins: Look.line
            spacing: 0

            Command {
                id: pausing

                Layout.fillHeight: true
                Layout.preferredWidth: Math.max(pauseProbe.implicitWidth, resumeProbe.implicitWidth)
                quiet: true
                glyph: head.paused ? "play-fill" : "pause-fill"
                text: head.paused ? i18n("Resume") : i18n("Pause")
                onClicked: head.daemon.act("SetPaused", [!head.paused])
            }

            Rectangle {
                Layout.fillHeight: true
                visible: head.listed
                implicitWidth: Look.line
                color: Look.nightLine
            }

            Command {
                Layout.fillHeight: true
                visible: head.listed
                quiet: true
                glyph: "skip-forward"
                text: i18n("Next")
                onClicked: head.daemon.act("Next", [head.next], "Playlists1")
            }

            Rectangle {
                Layout.fillHeight: true
                implicitWidth: Look.line
                color: Look.nightLine
            }

            Volume {
                id: volume

                Layout.fillHeight: true
                muted: head.muted
                onSpeakerClicked: head.daemon.act("SetMuted", [!head.muted])
                onMoved: owner.set(volume.value)

                Binding on value {
                    value: owner.value
                    when: !volume.pressed
                    restoreMode: Binding.RestoreNone
                }
            }
        }
    }

    ValueOwner {
        id: owner

        reported: head.current.volume ?? 0
        send: (value, done) => {
            head.daemon.act("SetVolume", [value], undefined, done, () => done());
            if (head.muted)
                head.daemon.act("SetMuted", [false]);
        }
    }
}
