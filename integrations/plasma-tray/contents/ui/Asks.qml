import QtQuick
import QtQuick.Layouts
import "../look"

Rectangle {
    id: asks

    required property var daemon
    property var inputs: ({})
    readonly property var screens: {
        const shown = inputs.shown ?? {};
        const names = Object.keys(shown).filter(name => !name.startsWith("preview:"));
        return names.filter((name, at) => names.findIndex(other => shown[other].scene === shown[name].scene) === at);
    }
    readonly property bool asking: column.implicitHeight > 0
    readonly property alias scroll: scroll

    visible: asking
    implicitHeight: asking ? Math.min(column.implicitHeight, Look.controlHeight * 4.5) + 2 * Look.e3 + Look.line : 0
    color: Look.nightHigh

    Rectangle {
        width: parent.width
        height: Look.line
        color: Look.nightLine
    }

    Connections {
        target: asks.Window.window

        function onActiveFocusItemChanged() {
            const item = asks.Window.activeFocusItem;
            let up = item;
            while (up && up !== column)
                up = up.parent;
            if (!up)
                return;
            const at = item.mapToItem(column, 0, 0).y;
            scroll.contentY = Math.max(Math.min(scroll.contentY, at), at + item.height - scroll.height);
        }
    }

    Flickable {
        id: scroll

        anchors.fill: parent
        anchors.margins: Look.e3
        anchors.leftMargin: Look.e4
        anchors.rightMargin: Look.e4
        contentWidth: width
        contentHeight: column.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        ColumnLayout {
            id: column

            width: scroll.width
            spacing: Look.e4

            Repeater {
                model: asks.screens

                delegate: Ask {
                    required property string modelData

                    Layout.fillWidth: true
                    daemon: asks.daemon
                    inputs: asks.inputs
                    output: modelData
                }
            }
        }
    }
}
