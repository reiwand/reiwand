import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: swarm

    required property var tools
    readonly property var list: tools.info?.waves ?? []
    readonly property var whats: ["alpha", "size", "position"]
    readonly property var bases: ["top", "floor"]
    readonly property var fresh: ({
            "oscillate": {
                "what": "alpha",
                "from": "floor",
                "freq": [0.3, 0.3],
                "scale": [0.2, 1],
                "phase": [0, 1]
            }
        })

    function force(index) {
        return JSON.parse(tools.page.editor.value(SceneSwarmKnobs.pointer(tools.system, "/forces/" + index)) || "null");
    }

    function span(pair, digits) {
        const ends = (pair ?? [0, 0]).map(v => Number(v).toLocaleString(Qt.locale(), "f", digits));
        return ends[0] === ends[1] ? ends[0] : App.tr("%1 to %2", ends[0], ends[1]);
    }

    function patch(wave, change, gesture) {
        const v = force(wave.index);
        change(v.oscillate);
        tools.edit("force", {
                "index": wave.index,
                "force": v
            }, gesture);
    }

    SceneRowFit {
        PanelHeading {
            Layout.fillWidth: true
            level: 4
            text: App.tr("Fades and pulses")
        }

        QQC2.Button {
            objectName: "waveAdd"
            text: App.tr("Add a pulse")
            onClicked: swarm.tools.edit("force", {
                "force": swarm.fresh
            })
        }
    }

    SceneRepeater {
        id: listed

        rows: swarm.list

        delegate: ColumnLayout {
            id: row

            readonly property var modelData: listed.rows[index]
            required property int index
            readonly property var live: (modelData, swarm.force(modelData.index)?.oscillate ?? ({}))
            readonly property bool moves: live.what === "position"

            function pair(low, high) {
                return [low, high].map(v => Math.round(v * 100) / 100);
            }

            Layout.fillWidth: true

            SceneRowFit {
                QQC2.ComboBox {
                    objectName: "waveWhat"
                    model: [App.tr("Opacity"), App.tr("Size"), App.tr("Position")]
                    currentIndex: Math.max(0, swarm.whats.indexOf(row.modelData.what))
                    onActivated: i => swarm.patch(row.modelData, o => {
                        o.what = swarm.whats[i];
                        if (o.what === "position")
                            o.from = "top";
                    })
                }

                QQC2.ComboBox {
                    objectName: "waveFrom"
                    visible: !row.moves
                    model: [App.tr("Dive from the top"), App.tr("Rise from the floor")]
                    currentIndex: Math.max(0, swarm.bases.indexOf(row.modelData.from))
                    onActivated: i => swarm.patch(row.modelData, o => o.from = swarm.bases[i])
                }
            }

            RowLayout {
                Layout.fillWidth: true

                QQC2.CheckBox {
                    id: shared
                    objectName: "waveShared"
                    Accessible.name: sharedWords.text
                    checked: row.modelData.shared
                    onToggled: swarm.patch(row.modelData, o => {
                        if (checked)
                            o.random = "shared";
                        else {
                            delete o.random;
                            o.number = "force";
                        }
                    })
                }

                QQC2.Label {
                    id: sharedWords
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    text: App.tr("One random number for speed, size and phase")
                    TapHandler {
                        onTapped: {
                            shared.toggle();
                            shared.toggled();
                        }
                    }
                }
            }

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: App.tr("How far it swings") + " · " + swarm.span(row.modelData.scale, row.moves ? 0 : 2)
            }

            SceneRangeSlider {
                objectName: "waveScale"
                Layout.fillWidth: true
                editor: swarm.tools.page.editor
                from: 0
                to: row.moves ? 200 : 1
                Accessible.name: App.tr("How far it swings")
                first.value: row.modelData.scale[0]
                second.value: row.modelData.scale[1]
                first.onMoved: swarm.patch(row.modelData, o => o.scale = [first.value, Math.max(first.value, second.value)].map(v => Math.round(v * 100) / 100), true)
                second.onMoved: swarm.patch(row.modelData, o => o.scale = [Math.min(first.value, second.value), second.value].map(v => Math.round(v * 100) / 100), true)
            }

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: App.tr("Swings a second") + " · " + swarm.span(row.live.freq, 2)
            }

            SceneRangeSlider {
                objectName: "waveFreq"
                Layout.fillWidth: true
                editor: swarm.tools.page.editor
                from: 0
                to: 5
                Accessible.name: App.tr("Swings a second")
                first.value: (row.live.freq ?? [0, 0])[0]
                second.value: (row.live.freq ?? [0, 0])[1]
                first.onMoved: swarm.patch(row.modelData, o => o.freq = row.pair(first.value, Math.max(first.value, second.value)), true)
                second.onMoved: swarm.patch(row.modelData, o => o.freq = row.pair(Math.min(first.value, second.value), second.value), true)
            }

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: App.tr("Where in the swing it starts, in turns") + " · " + swarm.span(row.live.phase, 2)
            }

            SceneRangeSlider {
                objectName: "wavePhase"
                Layout.fillWidth: true
                editor: swarm.tools.page.editor
                from: -40
                to: 40
                Accessible.name: App.tr("Where in the swing it starts, in turns")
                first.value: (row.live.phase ?? [0, 0])[0]
                second.value: (row.live.phase ?? [0, 0])[1]
                first.onMoved: swarm.patch(row.modelData, o => o.phase = row.pair(first.value, Math.max(first.value, second.value)), true)
                second.onMoved: swarm.patch(row.modelData, o => o.phase = row.pair(Math.min(first.value, second.value), second.value), true)
            }

            SceneSwarmWaveSway {
                Layout.fillWidth: true
                waves: swarm
                row: row
            }

            SceneSwarmWavePlot {
                Layout.fillWidth: true
                wave: row.modelData
            }
        }
    }
}
