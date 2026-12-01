import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ColumnLayout {
    id: panel

    required property var page
    property var listens: []

    function load() {
        const found = JSON.parse(page.editor.value("/scene/listens") || "[]");
        listens = Array.isArray(found) ? found : [];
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
            text: [String(index), panel.word(listen.channel), panel.word(listen.analysis), panel.word(listen.kind)].join(" · ")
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
                        "channel": "average",
                        "analysis": "bands"
                    }
                });
            panel.load();
            panel.page.editor.select("/scene/listens/" + (panel.listens.length - 1));
        }
    }
}
