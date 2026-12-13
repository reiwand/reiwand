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

    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        visible: sway.row.moves
        text: App.tr("Up and down ahead, in turns") + " · " + Number(sway.live.y ?? 0.25).toLocaleString(Qt.locale(), "f", 2)
    }

    SceneSlider {
        objectName: "waveAhead"
        Layout.fillWidth: true
        visible: sway.row.moves
        from: 0
        to: 1
        value: sway.live.y ?? 0.25
        Accessible.name: App.tr("Up and down ahead, in turns")
        onMoved: sway.waves.patch(sway.row.modelData, o => o.y = Math.round(value * 100) / 100, true)
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.text: App.tr("A quarter of a turn swings in a circle, none or half a turn along a diagonal")
    }
}
