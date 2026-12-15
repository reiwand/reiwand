import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Controls.impl
import io.github.reiwand.app

Row {
    id: status

    property string text
    property string tone
    property string icon: Tone.icon(tone)
    property bool lit: false
    property real wrap: 0
    property int align: Text.AlignLeft
    property real size: Look.statusIcon
    property real pixels: Look.tBody
    property color ink: Look.frost
    property string action
    property bool actionOff: false

    signal acted

    spacing: Look.statusGap
    Accessible.role: Accessible.StaticText
    Accessible.name: text

    IconImage {
        anchors.verticalCenter: parent.verticalCenter
        name: status.icon
        sourceSize: Qt.size(status.size, status.size)
        color: Tone.of(status.tone, status.lit, status.lit ? Look.night : Look.mist)
    }

    Text {
        anchors.verticalCenter: parent.verticalCenter
        width: status.wrap > 0 ? Math.min(implicitWidth, status.wrap - status.size - Look.statusGap - (act.visible ? act.width + Look.statusGap : 0)) : implicitWidth
        text: status.text
        wrapMode: Text.WordWrap
        horizontalAlignment: status.align
        font.family: Look.textFont
        font.pixelSize: status.pixels
        font.weight: Font.Medium
        color: status.lit ? Look.night : status.ink
    }

    QQC2.Button {
        id: act

        anchors.verticalCenter: parent.verticalCenter
        visible: status.action !== ""
        enabled: !status.actionOff
        flat: true
        text: status.action
        onClicked: status.acted()
    }
}
