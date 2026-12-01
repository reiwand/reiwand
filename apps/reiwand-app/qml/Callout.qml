import QtQuick
import QtQuick.Shapes
import io.github.reiwand.app

Item {
    id: callout

    property Item target: null
    property bool aiming: true
    property string side: ""
    property real tip: width / 2
    property color fill: Look.night
    property color edge: Look.nightLine
    property real corner: Look.panelRadius
    readonly property real beak: Look.e3
    readonly property real topBeak: side === "top" ? beak : 0
    readonly property real bottomBeak: side === "bottom" ? beak : 0
    readonly property real point: Math.max(corner + beak, Math.min(width - corner - beak, tip))

    function aim() {
        if (!target || !target.visible || !parent || width <= 0) {
            if (aiming)
                side = "";
            return;
        }
        const at = target.mapToItem(callout, target.width / 2, 0);
        tip = at.x;
        if (!aiming)
            return;
        const under = at.y + target.height;
        const near = target.height <= 4 * Look.optionHeight && at.x >= 0 && at.x <= width;
        side = !near ? "" : Math.abs(under) <= beak + Look.e2 ? "top" : Math.abs(at.y - height) <= beak + Look.e2 ? "bottom" : "";
    }

    function outline() {
        const w = width - 1, h = height - 1, r = corner, b = beak, p = point - 0.5;
        const t = topBeak + 0.5, d = h - bottomBeak;
        const head = side === "top" ? `L ${p - b} ${t} L ${p} ${t - b} L ${p + b} ${t} ` : "";
        const foot = side === "bottom" ? `L ${p + b} ${d} L ${p} ${d + b} L ${p - b} ${d} ` : "";
        return `M ${r + 0.5} ${t} ${head}L ${w - r} ${t} A ${r} ${r} 0 0 1 ${w} ${t + r} L ${w} ${d - r} A ${r} ${r} 0 0 1 ${w - r} ${d} ${foot}L ${r + 0.5} ${d} A ${r} ${r} 0 0 1 0.5 ${d - r} L 0.5 ${t + r} A ${r} ${r} 0 0 1 ${r + 0.5} ${t} Z`;
    }

    Connections {
        function onXChanged() {
            Qt.callLater(callout.aim);
        }

        function onYChanged() {
            Qt.callLater(callout.aim);
        }

        function onVisibleChanged() {
            Qt.callLater(callout.aim);
        }

        target: callout.parent
    }

    onWidthChanged: Qt.callLater(aim)
    onHeightChanged: Qt.callLater(aim)
    onTargetChanged: Qt.callLater(aim)

    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            fillColor: callout.fill
            strokeColor: callout.edge
            strokeWidth: Look.line

            PathSvg {
                path: callout.outline()
            }
        }
    }
}
