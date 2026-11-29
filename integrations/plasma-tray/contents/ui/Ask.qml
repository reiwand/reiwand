import QtQuick
import QtQuick.Layouts
import "../look"

ColumnLayout {
    id: ask

    required property var daemon
    property var inputs: ({})
    property string output: ""
    property bool open: false
    readonly property alias logic: logic
    readonly property var labels: ({
            "audio": daemon.tr("Sound"),
            "pointer": daemon.tr("Pointer"),
            "clicks": daemon.tr("Clicks"),
            "media": daemon.tr("Media playing"),
            "media_network": daemon.tr("Media playing, with network"),
            "audio_network": daemon.tr("Sound, with network"),
            "rgb": daemon.tr("RGB lighting")
        })
    readonly property string said: logic.problem || (logic.pending ? daemon.tr("Confirm it in the desktop notification.") : logic.quiet ? daemon.tr("The notification was closed without an answer; try again in a few minutes.") : "")

    visible: logic.ask.inputs.length > 0
    spacing: Look.e2
    Accessible.name: daemon.tr("The wallpaper %1 asks for your permission:", logic.ask.title)
    onVisibleChanged: open = false

    Consent {
        id: logic

        visible: false
        daemon: ask.daemon
        inputs: ask.inputs
        output: ask.output
    }

    Flow {
        id: line

        Layout.fillWidth: true
        spacing: Look.e2

        Words {
            width: Math.min(implicitWidth, line.width)
            height: Look.tBody * 1.6
            verticalAlignment: Text.AlignVCenter
            text: String(logic.ask.title)
            font.weight: Font.DemiBold
        }

        Repeater {
            model: logic.ask.inputs

            delegate: Rectangle {
                required property string modelData

                implicitWidth: chip.implicitWidth + 2 * Look.e2
                implicitHeight: Look.tBody * 1.6
                radius: height / 2
                color: Look.nightLine

                Words {
                    id: chip

                    anchors.centerIn: parent
                    text: ask.labels[parent.modelData] ?? parent.modelData
                    font.pixelSize: Look.tFoot
                }
            }
        }
    }

    Words {
        Layout.fillWidth: true
        visible: ask.open
        text: logic.ask.inputs.map(input => logic.explained[input].join(": ")).join("\n")
        soft: true
        font.pixelSize: Look.tFoot
        wrapMode: Text.Wrap
    }

    Words {
        Layout.fillWidth: true
        visible: ask.said !== ""
        text: ask.said
        color: logic.problem ? Look.coral : Look.mist
        font.pixelSize: Look.tFoot
        wrapMode: Text.Wrap
    }

    RowLayout {
        spacing: Look.e2

        Command {
            glyph: "check"
            text: ask.daemon.tr("Allow")
            enabled: !logic.pending && !logic.quiet
            onClicked: logic.answer(true)
        }

        Command {
            quiet: true
            text: ask.daemon.tr("Not now")
            onClicked: logic.answer(false)
        }

        Command {
            quiet: true
            glyph: ask.open ? "caret-up" : "caret-down"
            text: ask.daemon.tr("Details")
            onClicked: ask.open = !ask.open
        }
    }
}
