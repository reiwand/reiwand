import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: senses
    spacing: Kirigami.Units.smallSpacing

    required property var panel
    required property var field
    readonly property var ys: ["down", "up"]
    readonly property var depths: ["away", "toward"]
    readonly property var clocks: ["with_prewarm", "after_prewarm"]

    QQC2.Label {
        text: App.tr("Reads the noise")
    }

    QQC2.ComboBox {
        objectName: "noiseSampleY"
        Layout.fillWidth: true
        model: [App.tr("Down, as the canvas"), App.tr("Up, mirrored")]
        currentIndex: Math.max(0, senses.ys.indexOf(senses.field.sample_y))
        onActivated: index => senses.panel.patch(senses.field.index, n => n.sample_y = senses.ys[index])
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.text: App.tr("Upwards reads the noise as a program that counts y upwards does: the swirls come out mirrored top to bottom, while the particles keep their way")
    }

    QQC2.Label {
        text: App.tr("Reads depth")
    }

    QQC2.ComboBox {
        objectName: "noiseSampleDepth"
        Layout.fillWidth: true
        model: [App.tr("Away from the viewer"), App.tr("Toward the viewer")]
        currentIndex: Math.max(0, senses.depths.indexOf(senses.field.sample_depth))
        onActivated: index => senses.panel.patch(senses.field.index, n => n.sample_depth = senses.depths[index])
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.text: App.tr("With perspective, toward the viewer reads the noise as a program whose depth grows toward the viewer does: the swirls come out mirrored front to back, and the depth push turns with them, while the particles keep their place")
    }

    QQC2.Label {
        text: App.tr("Drift clock")
    }

    QQC2.ComboBox {
        objectName: "noiseClock"
        Layout.fillWidth: true
        model: [App.tr("Runs during the prewarm"), App.tr("Starts with the first frame")]
        currentIndex: Math.max(0, senses.clocks.indexOf(senses.field.clock))
        onActivated: index => senses.panel.patch(senses.field.index, n => n.clock = senses.clocks[index])
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.text: App.tr("Starting with the first frame holds the drift still while the system prewarms, so the first frame shows particles that have already flowed in the field on screen")
    }
}
