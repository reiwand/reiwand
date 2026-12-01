import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Item {
    id: volume

    property string speaker: ""
    property string speakerText: ""
    property string speakerTip: speakerText
    property var editor: null
    property alias from: level.from
    property alias to: level.to
    property alias stepSize: level.stepSize
    property alias value: level.value
    property alias pressed: level.pressed
    property alias slider: level
    property real railWidth: 0
    property bool muted: false
    property string name: ""
    readonly property int pad: Look.e2
    readonly property bool lit: light.lit
    readonly property alias pill: light.pill
    readonly property alias light: light
    readonly property alias button: button

    signal moved
    signal speakerClicked

    implicitWidth: row.implicitWidth + pad * 2
    implicitHeight: Math.max(row.implicitHeight, Look.controlHeight)
    Accessible.role: Accessible.Grouping
    Accessible.name: name

    VolumeLight {
        id: light

        anchors.fill: parent
        slider: level
        keys: level.visualFocus || button.visualFocus
    }

    Row {
        id: row

        x: volume.pad
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.e1

        QQC2.ToolButton {
            id: button

            anchors.verticalCenter: parent.verticalCenter
            visible: volume.speaker !== ""
            icon.name: volume.speaker
            text: volume.speakerText
            display: QQC2.AbstractButton.IconOnly
            Accessible.name: text
            QQC2.ToolTip.text: volume.speakerTip
            QQC2.ToolTip.visible: hovered && volume.speakerTip !== ""
            onClicked: volume.speakerClicked()

            background: Rectangle {
                implicitWidth: Look.toolHeight
                implicitHeight: Look.toolHeight
                radius: Look.radiusSmall
                color: button.down ? Look.night : button.hovered ? Look.nightLine : "transparent"
            }
        }

        SceneSlider {
            id: level

            anchors.verticalCenter: parent.verticalCenter
            editor: volume.editor
            width: volume.railWidth > 0 ? volume.railWidth : implicitWidth
            wheelEnabled: false
            Accessible.name: volume.name
            onMoved: volume.moved()

            Binding {
                target: level.handle
                property: "lit"
                value: false
            }

            Binding {
                target: level
                property: "dim"
                value: volume.muted
            }
        }
    }
}
