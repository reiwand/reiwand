import QtQuick
import QtQuick.Controls.impl
import QtQuick.Templates as T
import io.github.reiwand.app

T.ItemDelegate {
    id: control

    property bool chosen: false

    implicitWidth: Math.max(implicitBackgroundWidth + leftInset + rightInset, implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: Math.max(implicitBackgroundHeight + topInset + bottomInset, implicitContentHeight + topPadding + bottomPadding)
    leftPadding: Look.e3
    rightPadding: Look.e3
    spacing: Look.e3
    font.family: Look.textFont
    font.pixelSize: Look.tBody
    font.weight: highlighted || chosen ? Font.DemiBold : Font.Normal
    T.ToolTip.visible: hovered && label.truncated
    T.ToolTip.text: text
    T.ToolTip.delay: Qt.styleHints.mousePressAndHoldInterval

    contentItem: Item {
        implicitWidth: label.implicitWidth + check.width + control.spacing
        implicitHeight: Math.max(label.implicitHeight, check.height)

        Text {
            id: label

            width: parent.width - check.width - control.spacing
            height: parent.height
            text: control.text
            font: control.font
            elide: Text.ElideMiddle
            verticalAlignment: Text.AlignVCenter
            color: control.highlighted ? Look.night : control.enabled ? Look.frost : Look.mistLow
        }

        IconImage {
            id: check

            x: parent.width - width
            y: (parent.height - height) / 2
            width: Look.icon
            height: Look.icon
            sourceSize: Qt.size(Look.icon, Look.icon)
            name: "check-bold"
            visible: control.chosen
            color: label.color
            Accessible.ignored: true
        }
    }

    background: Option {
        lit: control.highlighted
        over: control.hovered
        down: control.down
    }
}
