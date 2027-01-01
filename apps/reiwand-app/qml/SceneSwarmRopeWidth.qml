import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ColumnLayout {
    id: girth

    required property var strands
    readonly property var measure: strands.info.rope?.width ?? 4
    readonly property bool sized: typeof measure === "object"
    readonly property real amount: sized ? measure.by_size : measure
    readonly property real step: sized ? 0.05 : 0.5

    function set(amount, sized, gesture) {
        strands.set("rope", {
                "width": sized ? {
                    "by_size": amount
                } : amount
            }, gesture);
    }

    spacing: 2

    RowLayout {
        Layout.fillWidth: true

        QQC2.Label {
            text: App.tr("Width")
        }

        SceneSlider {
            objectName: "ropeWidth"
            Layout.fillWidth: true
            from: 0
            to: girth.sized ? 4 : 64
            stepSize: girth.step
            value: girth.amount
            onMoved: girth.set(Math.round(Math.round(value / girth.step) * girth.step * 100) / 100, girth.sized, true)
        }
    }

    QQC2.Label {
        Layout.fillWidth: true
        text: App.tr("How the width is counted")
        wrapMode: Text.Wrap
    }

    QQC2.ComboBox {
        objectName: "ropeWidthBy"
        Layout.fillWidth: true
        model: [App.tr("In pixels"), App.tr("By the size of each particle")]
        currentIndex: girth.sized ? 1 : 0
        onActivated: index => {
            if ((index === 1) !== girth.sized)
                girth.set(index === 1 ? 1 : 4, index === 1);
        }
    }
}
