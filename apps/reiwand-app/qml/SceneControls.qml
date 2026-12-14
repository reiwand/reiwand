import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
    id: scene

    required property var daemon
    required property string output
    property var props: ({})
    property var inputs: ({})
    property var folded: ({})
    property string problem: ""
    property bool tools: true
    property bool rows: false
    readonly property string packageId: props.package ?? ""
    readonly property var uses: (inputs.shown ?? {})[output] ?? {}
    readonly property var fields: (props.fields ?? []).filter(field => field.visible && !scene.closed(field.group))

    function load() {
        daemon.query("GetSceneProperties", [output], "Daemon1", reply => {
            if (!scene)
                return;
            const fresh = Object.assign({}, scene.folded);
            (reply.fields ?? []).filter(f => f.kind === "group" && !((reply.package + "/" + f.key) in fresh)).forEach(f => fresh[reply.package + "/" + f.key] = f.collapsed);
            scene.folded = fresh;
            scene.props = reply;
        }, () => scene && (scene.props = ({})));
        daemon.query("GetInputs", [], "Inputs1", reply => scene && (scene.inputs = reply));
    }

    function closed(group) {
        return group !== "" && folded[packageId + "/" + group] === true;
    }

    function set(key, value, done) {
        daemon.act("SetSceneProperty", [output, key, JSON.stringify(value)], undefined, () => done && done(), () => done && done());
    }

    Component.onCompleted: load()

    Connections {
        target: scene.daemon

        function onUpdated(topic) {
            if (["state", "inputs", "profiles"].includes(topic))
                reload.restart();
        }
    }

    Timer {
        id: reload

        interval: 300
        onTriggered: scene.load()
    }

    ListRow {
        id: screenClicks

        readonly property bool unreached: (scene.inputs.unreached ?? []).includes(scene.output)

        Layout.fillWidth: true
        visible: scene.uses.clicks === true
        kind: "switch"
        off: unreached
        text: scene.daemon.tr("Clicks and taps on this screen")
        note: scene.problem !== "" ? scene.problem : unreached ? scene.daemon.tr("Clicks and taps cannot reach the wallpaper of this screen here, so this wallpaper does not react to them.") : ""
        noteTone: scene.problem !== "" ? "coral" : ""
        checked: (scene.inputs.clicks ?? []).includes(scene.output)
        onToggled: scene.daemon.act("SetClicks", [scene.output, checked], "Inputs1", () => scene && scene.load(), error => {
            if (!scene)
                return;
            scene.problem = Faults.said(error);
            scene.load();
        })

        Connections {
            target: scene

            function onInputsChanged() {
                screenClicks.checked = Qt.binding(() => (scene.inputs.clicks ?? []).includes(scene.output));
            }
        }
    }

    ScenePresets {
        Layout.fillWidth: true
        visible: scene.packageId !== "" && !scene.rows
        daemon: scene.daemon
        output: scene.output
        props: scene.props
        tools: scene.tools
        onReset: scene.load()
    }

    SceneRepeater {
        id: listed

        rows: scene.fields

        delegate: scene.rows ? piece : field
    }

    ListRow {
        readonly property var labels: scene.props.preset_labels ?? []

        Layout.fillWidth: true
        visible: scene.rows && labels.length > 0
        kind: "choice"
        text: scene.daemon.tr("Author's preset")
        options: labels.map(preset => preset.label)
        onChosen: index => scene.daemon.act("ApplyScenePreset", [scene.output, labels[index].value])
    }

    Component {
        id: field

        SceneField {
            required property int index
            modelData: listed.rows[index]

            Layout.fillWidth: true
            daemon: scene.daemon
            output: scene.output
            folded: scene.closed(modelData.key)
            onEdited: (key, value) => scene.set(key, value)
            onFold: (key, on) => {
                const next = Object.assign({}, scene.folded);
                next[scene.packageId + "/" + key] = on;
                scene.folded = next;
            }
        }
    }

    Component {
        id: piece

        Loader {
            id: slot

            required property int index
            readonly property var row: listed.rows[index]
            readonly property bool simple: ["bool", "slider", "combo", "file", "folder"].includes(row.kind) && (row.label ?? "") !== ""

            Layout.fillWidth: true
            Layout.leftMargin: simple ? 0 : Look.rowSide
            Layout.rightMargin: simple ? 0 : Look.rowEnd
            sourceComponent: !simple ? full : ["file", "folder"].includes(row.kind) ? chooser : option

            Component {
                id: option

                SceneOption {
                    modelData: slot.row
                    onTuned: (key, value, done) => scene.set(key, value, done)
                }
            }

            Component {
                id: chooser

                SceneFileRow {
                    modelData: slot.row
                    daemon: scene.daemon
                    onTuned: (key, value, done) => scene.set(key, value, done)
                }
            }

            Component {
                id: full

                SceneField {
                    modelData: slot.row
                    daemon: scene.daemon
                    output: scene.output
                    folded: scene.closed(slot.row.key)
                    onEdited: (key, value) => scene.set(key, value)
                    onFold: (key, on) => {
                        const next = Object.assign({}, scene.folded);
                        next[scene.packageId + "/" + key] = on;
                        scene.folded = next;
                    }
                }
            }
        }
    }
}
