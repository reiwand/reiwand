import QtQuick
import QtQuick.Layouts
import "../look"

ColumnLayout {
    id: permits

    required property var daemon
    property var inputs: ({})
    property string output: ""
    property var unconfirmed: []
    property string problem: ""
    readonly property var uses: (inputs.shown ?? {})[output] ?? ({})
    readonly property string scene: uses.scene ?? ""
    readonly property var granted: uses.granted ?? []
    readonly property var wanted: granted.concat(uses.without ?? [], uses.declared ?? [])
    readonly property var listed: ["audio", "pointer", "clicks", "media", "rgb", "network", "audio_network", "media_network"].filter(input => permits.shows(input))
    readonly property bool waiting: listed.some(input => permits.pending(input))
    readonly property bool closed: listed.some(input => permits.quiet(input))
    readonly property Names names: Names {
        daemon: permits.daemon
    }

    function shows(input) {
        if (!input.endsWith("_network"))
            return wanted.includes(input);
        return wanted.includes(input) && granted.includes("network") && granted.includes(input.split("_")[0]);
    }

    function among(map, input) {
        return ((map ?? {})[scene] ?? []).includes(input);
    }

    function pending(input) {
        return among(inputs.asking, input) || inputs.asking === undefined && unconfirmed.includes(input);
    }

    function quiet(input) {
        return among(inputs.quiet, input);
    }

    function decide(input, allow) {
        const scene = permits.scene;
        problem = "";
        unconfirmed = unconfirmed.filter(other => other !== input);
        daemon.act("Decide", [scene, uses.key ?? "", allow ? [input] : [], allow ? [] : [input]], "Inputs1", () => {}, error => permits && permits.failed(scene, input, error));
        if (allow && input === "clicks" && !(inputs.clicks ?? []).includes(output))
            daemon.act("SetClicks", [output, true], "Inputs1", () => {}, error => permits && permits.failed(scene, input, error));
    }

    function failed(scene, input, error) {
        if (scene !== permits.scene)
            return;
        if (String(error.name).endsWith(".Unconfirmed"))
            unconfirmed = unconfirmed.concat([input]);
        else
            problem = daemon.tr("Reiwand could not change this permission now; try again, or change it in Reiwand.");
    }

    visible: listed.length > 0
    spacing: 0
    onSceneChanged: {
        unconfirmed = [];
        problem = "";
    }

    Words {
        Layout.fillWidth: true
        Layout.leftMargin: Look.e4 + Look.icon + Look.e3
        Layout.rightMargin: Look.e4
        Layout.topMargin: Look.e2
        text: permits.daemon.tr("Permissions of this wallpaper")
        soft: true
        font.pixelSize: Look.tFoot
    }

    Repeater {
        model: permits.listed

        delegate: Toggle {
            id: toggle

            required property string modelData
            readonly property bool on: permits.granted.includes(modelData)

            Layout.fillWidth: true
            leftPadding: modelData.endsWith("_network") ? Look.e4 * 2 : Look.e4
            enabled: !permits.pending(modelData) && !permits.quiet(modelData)
            text: permits.names.of[modelData] ?? modelData
            checked: on
            onToggled: {
                permits.decide(modelData, checked);
                checked = Qt.binding(() => toggle.on);
            }
        }
    }

    Words {
        Layout.fillWidth: true
        Layout.leftMargin: Look.e4 + Look.icon + Look.e3
        Layout.rightMargin: Look.e4
        visible: text !== ""
        text: permits.problem || (permits.waiting ? permits.daemon.tr("Confirm it in the desktop notification.") : permits.closed ? permits.daemon.tr("The notification was closed without an answer; try again in a few minutes.") : "")
        color: permits.problem ? Look.coral : Look.mist
        font.pixelSize: Look.tFoot
        wrapMode: Text.Wrap
    }
}
