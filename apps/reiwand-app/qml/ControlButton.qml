import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Controls.impl
import io.github.reiwand.app

Item {
    id: control

    property string text
    property string icon
    property bool active: false
    property bool off: false
    property bool first: false
    property bool trailing: false
    property bool lights: true
    property string tip: ""
    property string reason: ""
    readonly property bool hovered: hover.hovered && !off
    readonly property bool last: {
        const shown = Array.from(parent?.children ?? []).filter(item => item.visible);
        return shown.length > 0 && shown[shown.length - 1] === control;
    }
    readonly property real start: first ? 0 : Look.line
    readonly property alias fill: fill
    readonly property alias glyph: glyph
    default property alias extra: more.data

    signal clicked

    implicitWidth: row.implicitWidth + Look.e4 * 2 - Look.e1
    implicitHeight: Look.controlHeight
    activeFocusOnTab: !off
    Accessible.role: Accessible.Button
    Accessible.name: text || tip
    Accessible.description: reason
    QQC2.ToolTip.visible: hover.hovered && (off ? reason : tip) !== ""
    QQC2.ToolTip.delay: 600
    QQC2.ToolTip.text: off ? reason : tip
    Keys.onReturnPressed: !off && clicked()
    Keys.onEnterPressed: !off && clicked()
    Keys.onSpacePressed: !off && clicked()

    HoverHandler {
        id: hover

        cursorShape: control.off ? Qt.ArrowCursor : Qt.PointingHandCursor
    }

    TapHandler {
        id: tap

        enabled: !control.off
        onTapped: control.clicked()
    }

    Rectangle {
        id: fill

        anchors.fill: parent
        anchors.topMargin: Look.line
        anchors.bottomMargin: Look.line
        anchors.leftMargin: control.start
        topLeftRadius: control.first ? Look.radius - Look.line : 0
        bottomLeftRadius: topLeftRadius
        topRightRadius: control.last ? Look.radius - Look.line : 0
        bottomRightRadius: topRightRadius
        color: !control.lights ? "transparent" : tap.pressed ? Look.nightLine : control.hovered ? Look.nightHigh : "transparent"
    }

    Rectangle {
        visible: !control.first
        width: Look.line
        height: parent.height
        color: Look.nightLine
    }

    Row {
        id: row

        x: control.start + Math.round((control.width - control.start - implicitWidth) / 2)
        opacity: control.off ? (control.text === "" ? 0.4 : 0.6) : 1
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.e2
        LayoutMirroring.enabled: control.trailing

        IconImage {
            id: glyph

            visible: control.icon !== ""
            anchors.verticalCenter: parent.verticalCenter
            name: control.icon
            sourceSize: Qt.size(Look.icon, Look.icon)
            color: control.off ? Look.mistLow : control.active ? Look.frost : Look.mist
        }

        Text {
            visible: control.text !== "" && more.children.length === 0
            anchors.verticalCenter: parent.verticalCenter
            text: control.text
            font.family: Look.textFont
            font.pixelSize: Look.tBody
            font.weight: Font.Medium
            color: control.off ? Look.mistLow : Look.frost
        }

        Row {
            id: more

            anchors.verticalCenter: parent.verticalCenter
            spacing: Look.e2
        }
    }

    FocusHalo {
        visible: control.activeFocus
        gap: 0
    }
}
