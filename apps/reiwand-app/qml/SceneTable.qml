import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: table

    required property var input
    readonly property var shown: Array.isArray(input.value) ? input.value.map(Number) : Array.isArray(input.field.default) ? input.field.default.map(Number) : []
    readonly property real low: shown.length ? Math.min(...shown) : 0
    readonly property real high: shown.length ? Math.max(...shown) : 0

    onShownChanged: line.requestPaint()

    Canvas {
        id: line

        objectName: "tableLine"
        Layout.fillWidth: true
        Layout.preferredHeight: Kirigami.Units.gridUnit * 2
        Accessible.name: SceneWords.label(table.input.field.key)
        onPaint: {
            const ctx = getContext("2d"), span = Math.max(table.high - table.low, 1e-6), n = table.shown.length;
            ctx.reset();
            ctx.strokeStyle = Kirigami.Theme.textColor;
            ctx.lineWidth = 1.5;
            ctx.beginPath();
            table.shown.forEach((v, i) => ctx.lineTo(i / Math.max(1, n - 1) * width, (1 - (v - table.low) / span) * (height - 2) + 1));
            ctx.stroke();
        }
    }

    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: Kirigami.Theme.disabledTextColor
        text: App.tr("%1 numbers, from %2 to %3, set by keys or by a script", table.shown.length, Number(table.low.toFixed(3)), Number(table.high.toFixed(3)))
    }
}
