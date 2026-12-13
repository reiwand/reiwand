import QtQuick
import QtQuick.Layouts
import "../look"

Item {
    id: choices

    property var model: []
    property string current: ""
    property Item opener: null
    signal picked(string value)

    implicitWidth: list.implicitWidth
    implicitHeight: list.implicitHeight + callout.topBeak + Look.e2

    Callout {
        id: callout

        anchors.fill: parent
        anchors.leftMargin: Look.e3
        anchors.rightMargin: Look.e3
        anchors.bottomMargin: Look.e2
        target: choices.opener
        aiming: false
        side: choices.opener ? "top" : ""
        fill: Look.nightHigh
        visible: choices.visible
    }

    ColumnLayout {
        id: list

        y: callout.topBeak
        width: parent.width
        spacing: 0

        Repeater {
            model: choices.model

            delegate: Option {
                required property var modelData

                Layout.fillWidth: true
                leftPadding: Look.e4 + Look.e5
                text: modelData[1]
                hint: modelData[0] === choices.current ? "✓" : ""
                onClicked: choices.picked(modelData[0])
            }
        }
    }
}
