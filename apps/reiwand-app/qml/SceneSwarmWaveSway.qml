import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: sway
    spacing: Kirigami.Units.smallSpacing

    required property var waves
    required property var row
    readonly property var live: row.live
    readonly property bool led: typeof live.y === "object" && live.y !== null
    readonly property var numbers: ["force", "particle"]
    readonly property var starts: ["birth", "one_step_before_birth"]

    QQC2.ComboBox {
        objectName: "waveNumber"
        Layout.fillWidth: true
        Layout.minimumWidth: Look.e8
        visible: sway.row.modelData.shared
        model: [App.tr("A number of this force"), App.tr("The particle's own number")]
        currentIndex: Math.max(0, sway.numbers.indexOf(sway.live.number))
        onActivated: i => sway.waves.patch(sway.row.modelData, o => o.number = sway.numbers[i])
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.text: App.tr("The particle's own number is the random number it was born with, as a table of births writes it, so two forces on one particle read the same number")
    }

    SceneRepeater {
        id: axes

        rows: [App.tr("How much across"), App.tr("How much up and down")]

        delegate: ColumnLayout {
            id: axis

            required property int index
            readonly property string modelData: axes.rows[index]

            Layout.fillWidth: true
            visible: sway.row.moves

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: axis.modelData + " · " + Math.round((sway.live.mask ?? [1, 1])[axis.index] * 100) + " %"
            }

            SceneSlider {
                Layout.fillWidth: true
                from: 0
                to: 1
                value: (sway.live.mask ?? [1, 1])[axis.index]
                Accessible.name: axis.modelData
                onMoved: sway.waves.patch(sway.row.modelData, o => {
                    const mask = (o.mask ?? [1, 1]).slice();
                    mask[axis.index] = Math.round(value * 100) / 100;
                    o.mask = mask;
                }, true)
            }
        }
    }

    QQC2.ComboBox {
        objectName: "waveY"
        Layout.fillWidth: true
        Layout.minimumWidth: Look.e8
        visible: sway.row.moves
        model: [App.tr("Up and down a quarter turn ahead"), App.tr("Up and down ahead by seconds of the number")]
        currentIndex: sway.led ? 1 : 0
        onActivated: i => sway.waves.patch(sway.row.modelData, o => o.y = i === 1 ? {
                "lead": 1
            } : "quarter_turn")
    }

    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        visible: sway.row.moves && sway.led
        text: App.tr("Seconds ahead for each unit of the number") + " · " + Number(sway.led ? sway.live.y.lead : 0).toLocaleString(Qt.locale(), "f", 2)
    }

    SceneSlider {
        objectName: "waveLead"
        Layout.fillWidth: true
        visible: sway.row.moves && sway.led
        from: -10
        to: 10
        value: sway.led ? sway.live.y.lead : 0
        Accessible.name: App.tr("Seconds ahead for each unit of the number")
        onMoved: sway.waves.patch(sway.row.modelData, o => o.y = {
                "lead": Math.round(value * 100) / 100
            }, true)
    }

    QQC2.ComboBox {
        objectName: "waveCounted"
        Layout.fillWidth: true
        Layout.minimumWidth: Look.e8
        visible: sway.row.moves
        model: [App.tr("Sways from its birth"), App.tr("Sways from one step before its birth")]
        currentIndex: Math.max(0, sway.starts.indexOf(sway.live.counted_from))
        onActivated: i => sway.waves.patch(sway.row.modelData, o => o.counted_from = sway.starts[i])
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.text: App.tr("From one step before its birth, a particle is first drawn with one step of the sway already taken, as in programs that count the sway one step earlier")
    }
}
