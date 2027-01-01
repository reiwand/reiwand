import QtQuick
import QtQuick.Controls.impl
import io.github.reiwand.app

FocusScope {
    id: search

    property alias text: input.text
    property string placeholder
    property real endRoom: ends.width > 0 ? ends.width + endInset - Look.searchSide + Look.e2 : 0
    readonly property alias ends: ends
    readonly property real endButton: height - 2 * Look.e1
    readonly property real endInset: Math.max(Look.e1, Look.searchSide - (endButton - Look.icon) / 2)

    signal accepted

    function begin(reason) {
        input.forceActiveFocus(reason);
    }

    implicitWidth: Look.searchWidth
    implicitHeight: Look.buttonHeight
    Accessible.role: Accessible.EditableText
    Accessible.name: placeholder

    Rectangle {
        anchors.fill: parent
        radius: Look.radius
        color: Look.nightHigh
        border.width: Look.line
        border.color: Look.nightLine

        FocusHalo {
            visible: search.activeFocus
            corner: Look.radius
        }
    }

    IconImage {
        id: glass

        x: Look.searchSide
        anchors.verticalCenter: parent.verticalCenter
        width: Look.icon
        height: Look.icon
        sourceSize.width: width
        sourceSize.height: height
        name: "magnifying-glass"
        color: Look.mist
    }

    TextInput {
        id: input

        anchors.left: glass.right
        anchors.leftMargin: Look.searchGap
        anchors.right: parent.right
        anchors.rightMargin: Look.searchSide + search.endRoom
        anchors.verticalCenter: parent.verticalCenter
        focus: true
        activeFocusOnTab: true
        clip: true
        font.family: Look.textFont
        font.pixelSize: Look.tBody
        color: Look.frost
        selectionColor: Look.frost
        selectedTextColor: Look.night
        selectByMouse: true
        Accessible.ignored: true
        onAccepted: search.accepted()

        Text {
            visible: !input.text && !input.preeditText
            anchors.verticalCenter: parent.verticalCenter
            text: search.placeholder
            font: input.font
            color: Look.mist
        }
    }

    TapHandler {
        onTapped: search.begin(Qt.MouseFocusReason)
    }

    Row {
        id: ends

        anchors.right: parent.right
        anchors.rightMargin: search.endInset
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.e2
    }
}
