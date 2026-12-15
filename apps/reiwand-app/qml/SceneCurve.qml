import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: curve

    required property var input
    readonly property var points: (held ?? (Array.isArray(input.value) ? input.value : [])).map(p => [Number(p[0]) || 0, Number(p[1]) || 0])
    readonly property var range: Array.isArray(input.field.range) ? input.field.range : [0, Math.max(1, peak)]
    property var held: null
    property int chosen: -1
    property var ghost: null
    property real peak: 1

    function at(x, y) {
        const t = Math.min(1, Math.max(0, x / plot.width)), v = range[0] + (1 - y / plot.height) * (range[1] - range[0]);
        return [Math.round(t * 1000) / 1000, Math.round(Math.max(range[0], v) * 1000) / 1000];
    }

    function send(points, gesture) {
        input.commit(points.slice().sort((a, b) => a[0] - b[0]), gesture);
    }

    function spot(p) {
        return Qt.point(p[0] * plot.width, (1 - (p[1] - range[0]) / Math.max(1e-6, range[1] - range[0])) * plot.height);
    }

    onPointsChanged: {
        if (!held)
            peak = Math.max(1, ...points.map(p => p[1] * 1.25));
        plot.requestPaint();
    }

    SceneHold {
        id: holding

        item: curve
    }

    QQC2.Label {
        text: App.tr("↑ Value")
        font.pixelSize: Look.tFoot
        color: Kirigami.Theme.disabledTextColor
    }

    Canvas {
        id: plot

        Layout.fillWidth: true
        Layout.preferredHeight: Kirigami.Units.gridUnit * 6
        onPaint: {
            const ctx = getContext("2d");
            ctx.reset();
            ctx.strokeStyle = Kirigami.Theme.disabledTextColor;
            ctx.strokeRect(0, 0, width, height);
            ctx.strokeStyle = Kirigami.Theme.highlightColor;
            ctx.lineWidth = 2;
            ctx.beginPath();
            curve.points.slice().sort((a, b) => a[0] - b[0]).forEach((p, i) => {
                const s = curve.spot(p);
                i ? ctx.lineTo(s.x, s.y) : ctx.moveTo(s.x, s.y);
            });
            ctx.stroke();
        }

        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.CrossCursor
            onPositionChanged: mouse => curve.ghost = [mouse.x, mouse.y]
            onExited: curve.ghost = null
            onClicked: mouse => {
                const added = curve.at(mouse.x, mouse.y);
                const sorted = curve.points.concat([added]).sort((a, b) => a[0] - b[0]);
                curve.chosen = sorted.indexOf(added);
                curve.send(sorted, false);
            }
        }

        Rectangle {
            visible: curve.ghost !== null && curve.held === null
            x: (curve.ghost?.[0] ?? 0) - width / 2
            y: (curve.ghost?.[1] ?? 0) - height / 2
            width: Kirigami.Units.gridUnit * 0.7
            height: width
            radius: width / 2
            color: "transparent"
            border.color: Kirigami.Theme.textColor
            opacity: 0.6
        }

        Repeater {
            model: curve.points.length

            delegate: Rectangle {
                id: knob

                required property int index
                readonly property point at: curve.spot(curve.points[index] ?? [0, 0])

                x: at.x - width / 2
                y: at.y - height / 2
                width: Kirigami.Units.gridUnit * 0.7
                height: width
                radius: width / 2
                color: index === curve.chosen ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor

                MouseArea {
                    anchors.fill: parent
                    anchors.margins: -Kirigami.Units.smallSpacing
                    hoverEnabled: true
                    cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                    onEntered: curve.ghost = null
                    onPressed: {
                        curve.chosen = knob.index;
                        curve.held = curve.points.slice();
                        holding.hold(true);
                    }
                    onPositionChanged: mouse => {
                        if (!pressed)
                            return;
                        const p = mapToItem(plot, mouse.x, mouse.y), points = curve.held.slice();
                        points[knob.index] = curve.at(p.x, p.y);
                        curve.held = points;
                        curve.send(points, true);
                    }
                    onReleased: {
                        curve.held = null;
                        holding.hold(false);
                    }
                    onCanceled: {
                        curve.held = null;
                        holding.hold(false);
                    }
                    onDoubleClicked: curve.send(curve.points.filter((_, i) => i !== knob.index), false)
                }
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true

        QQC2.Button {
            text: App.tr("Remove the point")
            icon.name: "list-remove"
            enabled: curve.chosen >= 0 && curve.chosen < curve.points.length
            onClicked: {
                curve.send(curve.points.filter((_, i) => i !== curve.chosen), false);
                curve.chosen = -1;
            }
        }

        Item {
            Layout.fillWidth: true
        }

        QQC2.Label {
            text: App.tr("Life →")
            font.pixelSize: Look.tFoot
            color: Kirigami.Theme.disabledTextColor
        }
    }
}
