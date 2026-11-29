import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Column {
    id: line

    required property var ask
    property real room: 0
    property var kept: ({})
    property bool open: false
    readonly property string scene: ask.scene
    readonly property string key: ask.key
    readonly property string name: ask.name
    readonly property var inputs: ask.inputs
    readonly property var allowed: inputs.filter(input => line.kept[input] !== false)
    readonly property var leftOut: inputs.filter(input => line.kept[input] === false)
    readonly property bool network: inputs.some(input => input.endsWith("_network"))
    readonly property string title: network ? App.tr("“%1” also asks to reach the network:", name) : App.tr("“%1” asks for:", name)
    readonly property string primary: App.tr("Allow")
    readonly property string quiet: App.tr("Without this")
    readonly property bool wide: room <= 0 || words.implicitWidth + Look.e3 + buttons.implicitWidth <= room
    readonly property alias rows: rows
    readonly property alias buttons: buttons
    readonly property alias words: words

    signal answered(var allow, var deny)

    function answer(allow, deny) {
        App.act("Decide", [scene, key, allow, deny], "Inputs1", () => {}, error => line && line.refused(error));
        answered(allow, deny);
    }

    function refused(error) {
        if (String(error.name).endsWith(".Unconfirmed"))
            applicationWindow().showPassiveNotification(App.tr("Confirm it in the desktop notification."));
        else
            App.backend.lastError = Faults.said(error);
    }

    spacing: Look.e2
    Accessible.role: Accessible.Grouping
    Accessible.name: title

    Item {
        anchors.right: parent.right
        width: line.wide ? words.implicitWidth + Look.e3 + buttons.implicitWidth : Math.max(words.implicitWidth, buttons.implicitWidth)
        height: line.wide ? Math.max(words.implicitHeight, buttons.implicitHeight) : words.implicitHeight + Look.e2 + buttons.implicitHeight

        Row {
            id: words

            anchors.right: line.wide ? buttons.left : parent.right
            anchors.rightMargin: line.wide ? Look.e3 : 0
            y: line.wide ? Math.round((parent.height - height) / 2) : 0
            spacing: Look.e2

            StatusLine {
                anchors.verticalCenter: parent.verticalCenter
                wrap: line.room > 0 ? line.room - chips.implicitWidth - words.spacing : 0
                icon: line.network ? "warning-circle" : "shield-check"
                tone: line.network ? "amber" : ""
                text: line.title
            }

            Row {
                id: chips

                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.e1

                Repeater {
                    model: line.inputs

                    delegate: Rectangle {
                        required property string modelData

                        implicitWidth: chip.implicitWidth + 2 * Look.e2
                        implicitHeight: Look.tBody * 1.7
                        radius: height / 2
                        color: Look.nightLine

                        Text {
                            id: chip

                            anchors.centerIn: parent
                            text: Permissions.chip(parent.modelData)
                            font.family: Look.textFont
                            font.pixelSize: Look.tFoot
                            font.weight: Font.Medium
                            color: Look.frost
                        }
                    }
                }
            }
        }

        ControlButtons {
            id: buttons

            anchors.right: parent.right
            y: line.wide ? Math.round((parent.height - height) / 2) : words.height + Look.e2
            label: line.title

            ControlButton {
                first: true
                icon: "check"
                text: line.primary
                onClicked: line.answer(line.allowed, line.leftOut)
            }

            ControlButton {
                text: line.quiet
                onClicked: line.answer([], line.inputs)
            }

            ControlButton {
                icon: line.open ? "caret-up" : "caret-down"
                active: line.open
                text: App.tr("Details")
                onClicked: line.open = !line.open
            }
        }
    }

    Column {
        anchors.right: parent.right
        visible: line.open
        width: Math.min(line.room > 0 ? line.room : Look.rowsWidth, Look.rowsWidth)
        spacing: Look.e2

        Repeater {
            id: rows

            model: line.inputs

            delegate: RowLayout {
                id: row

                required property string modelData
                readonly property alias pick: pick

                width: parent ? parent.width : 0
                spacing: Look.e3

                Request {
                    Layout.fillWidth: true
                    icon: Permissions.icon(row.modelData)
                    text: Permissions.title(row.modelData)
                    reason: Permissions.reason(row.modelData)
                }

                QQC2.Switch {
                    id: pick

                    Layout.alignment: Qt.AlignTop
                    checked: line.kept[row.modelData] !== false
                    Accessible.name: Permissions.title(row.modelData)
                    onToggled: {
                        const next = Object.assign({}, line.kept);
                        next[row.modelData] = checked;
                        line.kept = next;
                    }
                }
            }
        }
    }
}
