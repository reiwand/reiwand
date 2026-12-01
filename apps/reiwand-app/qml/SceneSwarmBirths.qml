import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ColumnLayout {
    id: births

    required property var emission
    readonly property var table: typeof emission.emitter.births === "object" && emission.emitter.births !== null ? emission.emitter.births : null
    readonly property bool point: (emission.emitter.shape ?? {}).point !== undefined
    readonly property int count: table ? table.time.length : 0
    readonly property real span: table && count > 0 ? table.time[count - 1] - table.time[0] : 0
    readonly property real shortest: Math.max(span, 1 / 60)

    function edit(args, gesture) {
        emission.tools.edit("births", Object.assign({
                    "emitter": emission.index
                }, args), gesture);
    }

    ColumnLayout {
        Layout.fillWidth: true

        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: !births.table ? App.tr("Births drawn by Reiwand") : births.table.end === "repeat" ? App.tr("%1 births written in the scene, again every %2 s", births.count, Math.round(births.table.period * 100) / 100) : App.tr("%1 births written in the scene, once", births.count)
        }

        QQC2.Button {
            Layout.fillWidth: true
            objectName: "birthsWrite"
            enabled: births.point
            text: births.table ? App.tr("Change the births…") : App.tr("Write the births…")
            onClicked: rows.open()
        }

        QQC2.Button {
            Layout.fillWidth: true
            visible: !births.table
            enabled: births.point
            text: App.tr("Births from a table…")
            onClicked: picker.open()
        }

        QQC2.Button {
            Layout.fillWidth: true
            visible: births.table !== null
            text: App.tr("Let Reiwand draw them")
            onClicked: births.edit({})
        }
    }

    QQC2.Label {
        Layout.fillWidth: true
        visible: !births.table && !births.point
        wrapMode: Text.Wrap
        opacity: 0.7
        text: App.tr("Only an emitter at a point can take its births from a table.")
    }

    SceneRowFit {
        visible: births.table !== null

        QQC2.CheckBox {
            text: App.tr("Start over")
            checked: births.table !== null && births.table.end === "repeat"
            onToggled: births.edit(checked ? {
                    "end": "repeat",
                    "period": Math.ceil(births.shortest)
                } : {
                    "end": "stop"
                })
        }

        QQC2.Label {
            visible: births.table !== null && births.table.end === "repeat"
            text: App.tr("Every %1 s", Math.round((births.table ? births.table.period : 0) * 100) / 100)
        }

        SceneSlider {
            Layout.fillWidth: true
            visible: births.table !== null && births.table.end === "repeat"
            from: births.shortest
            to: Math.max(60, births.table ? births.table.period : 0)
            value: births.table ? births.table.period : births.shortest
            onMoved: births.edit({
                    "end": "repeat",
                    "period": Math.max(births.shortest, Math.round(value * 100) / 100)
                }, true)
        }
    }

    Chooser {
        id: picker

        title: App.tr("Births from a table")
        nameFilters: [App.tr("Tables of births") + " (*.csv)"]
        onAccepted: births.edit({
                "file": App.path(selectedFile),
                "end": "stop"
            })
    }

    SceneSwarmBirthRows {
        id: rows

        tools: births.emission.tools
        emitter: births.emission.index
    }
}
