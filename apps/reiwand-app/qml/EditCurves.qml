import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: tool

    required property var page
    property string channel: "rgb"
    property var held: null
    property int chosen: -1
    property var ghost: null
    property var picking: null
    readonly property var curve: (page.values.curves ?? {})[channel] ?? {
        "points": [],
        "samples": []
    }

    function at(x, y) {
        return [x / plot.width, 1 - y / plot.height].map(v => Math.min(1, Math.max(0, v)));
    }

    function send(points) {
        page.run("curve", {
            "channel": channel,
            "points": points.map(p => p.map(v => v.toFixed(4)).join(","))
        });
    }

    onCurveChanged: {
        if (picking) {
            const gap = p => Math.hypot(p[0] - picking[0], p[1] - picking[1]);
            chosen = curve.points.reduce((best, p, i) => gap(p) < gap(curve.points[best]) ? i : best, 0);
            picking = null;
        }
        plot.requestPaint();
    }

    QQC2.ComboBox {
        Layout.fillWidth: true
        model: [App.tr("All channels"), App.tr("Red"), App.tr("Green"), App.tr("Blue")]
        onActivated: index => {
            tool.channel = ["rgb", "r", "g", "b"][index];
            tool.chosen = -1;
        }
    }

    QQC2.Label {
        text: App.tr("↑ Output")
        font: Kirigami.Theme.smallFont
        color: Kirigami.Theme.disabledTextColor
    }

    Canvas {
        id: plot

        Layout.fillWidth: true
        Layout.preferredHeight: width
        onPaint: {
            const ctx = getContext("2d"), samples = tool.curve.samples;
            ctx.reset();
            ctx.strokeStyle = Kirigami.Theme.disabledTextColor;
            ctx.strokeRect(0, 0, width, height);
            ctx.strokeStyle = Kirigami.Theme.textColor;
            ctx.lineWidth = 2;
            ctx.beginPath();
            samples.forEach((y, i) => ctx.lineTo(i / Math.max(1, samples.length - 1) * width, (1 - y) * height));
            ctx.stroke();
        }

        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.CrossCursor
            onPositionChanged: mouse => tool.ghost = [mouse.x, mouse.y]
            onExited: tool.ghost = null
            onClicked: mouse => {
                tool.picking = tool.at(mouse.x, mouse.y);
                tool.send(tool.curve.points.concat([tool.picking]));
            }
        }

        Rectangle {
            visible: tool.ghost !== null && tool.held === null
            x: (tool.ghost?.[0] ?? 0) - width / 2
            y: (tool.ghost?.[1] ?? 0) - height / 2
            width: Kirigami.Units.gridUnit * 0.8
            height: width
            radius: width / 2
            color: "transparent"
            border.color: Kirigami.Theme.textColor
            opacity: 0.6
        }

        Repeater {
            model: tool.curve.points.length

            delegate: Rectangle {
                required property int index
                readonly property var point: (tool.held ?? tool.curve.points)[index] ?? [0, 0]

                x: point[0] * plot.width - width / 2
                y: (1 - point[1]) * plot.height - height / 2
                width: Kirigami.Units.gridUnit * 0.8
                height: width
                radius: width / 2
                color: index === tool.chosen ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor

                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                    onEntered: tool.ghost = null
                    onPressed: {
                        tool.chosen = parent.index;
                        tool.held = tool.curve.points.slice();
                    }
                    onPositionChanged: mouse => {
                        if (!pressed)
                            return;
                        const spot = mapToItem(plot, mouse.x, mouse.y), points = tool.held.slice();
                        points[parent.index] = tool.at(spot.x, spot.y);
                        tool.held = points;
                        tool.send(points);
                    }
                    onReleased: tool.held = null
                    onDoubleClicked: {
                        if (tool.curve.points.length > 2)
                            tool.send(tool.curve.points.filter((point, i) => i !== parent.index));
                    }
                }
            }
        }
    }

    QQC2.Label {
        Layout.alignment: Qt.AlignRight
        text: App.tr("Input →")
        font: Kirigami.Theme.smallFont
        color: Kirigami.Theme.disabledTextColor
    }

    RowLayout {
        Layout.fillWidth: true

        QQC2.Button {
            text: App.tr("Remove the point")
            icon.name: "list-remove"
            enabled: tool.chosen >= 0 && tool.chosen < tool.curve.points.length && tool.curve.points.length > 2
            onClicked: {
                tool.send(tool.curve.points.filter((point, i) => i !== tool.chosen));
                tool.chosen = -1;
            }
        }

        QQC2.Button {
            text: App.tr("Reset this curve")
            icon.name: "edit-reset"
            onClicked: {
                tool.chosen = -1;
                tool.send([]);
            }
        }
    }
}
