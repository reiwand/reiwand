import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Kirigami.Dialog {
    id: dialog

    required property var tools
    required property int emitter
    property var rows: []
    readonly property int most: 16384
    readonly property int total: rows.reduce((sum, row) => sum + row.count, 0)
    readonly property bool fits: rows.length > 0 && total <= most
    readonly property var fresh: ({
            "time": 0,
            "count": 10,
            "offset": [0, 0],
            "velocity": [0, -100],
            "size": 8,
            "life": 2,
            "rotation": 0,
            "spin": 0,
            "frame": 0,
            "color": [1, 1, 1],
            "alpha": 1,
            "random": 0.5,
            "depth": 0,
            "depth_speed": 0
        })
    readonly property bool deep: typeof tools.info?.perspective === "object" && tools.info.perspective !== null

    function copy(value) {
        return JSON.parse(JSON.stringify(value));
    }

    function load() {
        const listed = (tools.info?.births ?? []).find(entry => entry.emitter === emitter);
        rows = copy(listed ? listed.groups : [fresh]);
    }

    function sorted(list) {
        return list.map((row, k) => [row, k]).sort((a, b) => a[0].time - b[0].time || a[1] - b[1]).map(pair => pair[0]);
    }

    function put(index, key, value) {
        const next = copy(rows);
        next[index][key] = value;
        rows = key === "time" ? sorted(next) : next;
    }

    function add() {
        const last = rows.length > 0 ? copy(rows[rows.length - 1]) : copy(fresh);
        if (rows.length > 0)
            last.time = Math.round((last.time + 1) * 1000) / 1000;
        rows = rows.concat([last]);
    }

    function remove(index) {
        rows = rows.filter((_, k) => k !== index);
    }

    function save() {
        tools.edit("births", {
            "emitter": emitter,
            "rows": sorted(rows)
        });
    }

    title: App.tr("Births written in the scene")
    standardButtons: Kirigami.Dialog.Save | Kirigami.Dialog.Cancel
    padding: Kirigami.Units.largeSpacing
    onAboutToShow: load()
    onAccepted: save()
    onRowsChanged: {
        const button = standardButton(Kirigami.Dialog.Save);
        if (button)
            button.enabled = fits;
    }

    ColumnLayout {
        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: App.tr("Each group starts that many particles at its time, all with these values. The groups are kept in time order.")
        }

        RowLayout {
            Repeater {
                model: [[App.tr("Time (s)"), 5], [App.tr("How many"), 8], [App.tr("Size (px)"), 5], [App.tr("Life (s)"), 5], [App.tr("Opacity"), 5]]

                delegate: QQC2.Label {
                    required property var modelData

                    Layout.preferredWidth: Kirigami.Units.gridUnit * modelData[1]
                    text: modelData[0]
                    elide: Text.ElideRight
                    font.bold: true
                }
            }
        }

        SceneRepeater {
            id: listed

            rows: dialog.rows

            delegate: SceneSwarmBirthRow {
                row: listed.rows[index]
                deep: dialog.deep
                onChanged: (key, value) => dialog.put(index, key, value)
                onRemoved: dialog.remove(index)
            }
        }

        SceneRowFit {
            QQC2.Button {
                objectName: "birthAdd"
                icon.name: "list-add"
                text: App.tr("Add a group")
                enabled: dialog.total < dialog.most
                onClicked: dialog.add()
            }

            QQC2.Label {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignRight
                color: dialog.fits ? Kirigami.Theme.textColor : Kirigami.Theme.negativeTextColor
                text: dialog.rows.length === 0 ? App.tr("Add at least one group") : dialog.rows.length > 1 ? App.tr("%1 births in %2 groups, at most %3", dialog.total, dialog.rows.length, dialog.most) : dialog.total > 1 ? App.tr("%1 births in 1 group, at most %2", dialog.total, dialog.most) : App.tr("1 birth in 1 group, at most %1", dialog.most)
            }
        }
    }
}
