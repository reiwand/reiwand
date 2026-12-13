import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ColumnLayout {
    id: panel

    required property var page
    property var listens: []
    property var heard: null
    readonly property var speeds: [["attack", App.tr("Attack"), 0.001, 2, 0.02], ["release", App.tr("Release"), 0.01, 10, 0.2]]

    function load() {
        const found = JSON.parse(page.editor.value("/scene/listens") || "[]");
        listens = Array.isArray(found) ? found : [];
        heard = JSON.parse(page.editor.value("/scene/audio") || "null");
    }

    function hear(key, value, usual) {
        const rounded = Math.round(value * 1000) / 1000;
        if (rounded !== (heard?.[key] ?? usual))
            page.run("canvas", {
                "audio": {
                    [key]: rounded
                }
            }, true);
    }

    function word(key) {
        return SceneWords.label(key, key);
    }

    onVisibleChanged: load()
    Component.onCompleted: load()

    Connections {
        function onViewChanged() {
            panel.load();
        }

        target: panel.page.editor
    }

    PanelHeading {
        level: 4
        text: App.tr("Audio inputs")
    }

    QQC2.Label {
        Layout.fillWidth: true
        visible: panel.listens.length === 0
        text: App.tr("Scripts read the sound with audio.heard(n) from the inputs listed here.")
        wrapMode: Text.Wrap
    }

    SceneRepeater {
        id: listed

        rows: panel.listens

        delegate: QQC2.ToolButton {
            required property int index
            readonly property var listen: listed.rows[index]

            Layout.fillWidth: true
            text: [String(index), panel.word(listen.channel), panel.word(listen.kind)].join(" · ")
            onClicked: panel.page.editor.select("/scene/listens/" + index)
        }
    }

    QQC2.ToolButton {
        icon.name: "list-add"
        text: App.tr("Add an audio input")
        enabled: panel.listens.length < 4
        onClicked: {
            panel.page.run("add", {
                "pointer": "/scene/listens/-",
                "value": {
                    "kind": "absolute",
                    "unit": "amplitude",
                    "channel": "average"
                }
            });
            panel.load();
            panel.page.editor.select("/scene/listens/" + (panel.listens.length - 1));
        }
    }

    PanelHeading {
        level: 4
        text: App.tr("How fast the scene hears")
    }

    Repeater {
        model: panel.speeds

        delegate: SceneValueRow {
            id: speed

            required property var modelData
            readonly property real now: panel.heard?.[modelData[0]] ?? modelData[4]

            text: modelData[0] === "attack" ? App.tr("Rises in %1 s", Math.round(now * 1000) / 1000) : App.tr("Falls in %1 s", Math.round(now * 1000) / 1000)

            SceneSlider {
                objectName: "hears_" + speed.modelData[0]
                Layout.fillWidth: true
                Layout.preferredWidth: Look.railWidth
                Accessible.name: speed.modelData[1]
                from: Math.log(speed.modelData[2])
                to: Math.log(speed.modelData[3])
                value: Math.log(speed.now)
                onMoved: panel.hear(speed.modelData[0], Math.exp(value), speed.modelData[4])
            }
        }
    }

    QQC2.ToolButton {
        objectName: "hearsUsual"
        visible: panel.heard !== null
        icon.name: "edit-undo"
        text: App.tr("Hear as the sound system does")
        onClicked: panel.page.run("canvas", {
            "audio": {
                "off": true
            }
        })
    }
}
