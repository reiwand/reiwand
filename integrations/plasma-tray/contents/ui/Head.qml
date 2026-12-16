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
    readonly property bool silent: next !== "" && (((current.outputs ?? {})[next] ?? {}).sound ?? "") === ""
    property alias pause: pausing

    enabled: daemon.pollError === ""
    spacing: Look.e3

    RowLayout {
        spacing: Look.e3

        Words {
            visible: head.next === ""
            text: i18n("All screens")
            soft: true
            font.pixelSize: Look.tFoot
        }

        Rectangle {
            Layout.preferredHeight: Look.controlHeight
            Layout.preferredWidth: group.implicitWidth + 2 * Look.line
            radius: Look.radius
            color: "transparent"
            border.width: Look.line
            border.color: Look.nightLine

            RowLayout {
                id: group

                anchors.fill: parent
                anchors.margins: Look.line
                spacing: 0

                Transport {
                    Layout.fillHeight: true
                    visible: head.next !== ""
                    glyph: "skip-back"
                    label: i18n("Previous")
                    reason: head.listed ? "" : i18n("No list on this screen")
                    onClicked: off || head.daemon.act("Previous", [head.next], "Playlists1")
                }

                Transport {
                    id: pausing

                    Layout.fillHeight: true
                    glyph: head.paused ? "play-fill" : "pause-fill"
                    label: head.paused ? i18n("Resume") : i18n("Pause")
                    onClicked: head.daemon.act("SetPaused", [!head.paused])
                }

                Transport {
                    Layout.fillHeight: true
                    visible: head.next !== ""
                    glyph: "skip-forward"
                    label: i18n("Next")
                    reason: head.listed ? "" : i18n("No list on this screen")
                    onClicked: off || head.daemon.act("Next", [head.next], "Playlists1")
                }

                Rectangle {
                    Layout.fillHeight: true
                    implicitWidth: Look.line
                    color: Look.nightLine
                }

                Volume {
                    id: volume

                    Layout.fillHeight: true
                    off: head.silent
                    reason: i18n("This wallpaper has no sound")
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
