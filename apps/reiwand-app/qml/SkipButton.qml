import QtQuick
import QtQuick.Controls as QQC2

Item {
    id: skip

    required property var host
    property bool back: false
    readonly property string label: back ? host.daemon.tr("Previous") : host.daemon.tr("Next")
    readonly property bool listed: host.playing !== null

    implicitWidth: button.implicitWidth
    implicitHeight: button.implicitHeight
    QQC2.ToolTip.visible: hover.hovered
    QQC2.ToolTip.delay: 600
    QQC2.ToolTip.text: listed ? label : host.daemon.tr("No list on this screen")

    HoverHandler {
        id: hover
    }

    QQC2.ToolButton {
        id: button

        anchors.fill: parent
        enabled: skip.listed
        display: QQC2.AbstractButton.IconOnly
        icon.name: skip.back ? "media-skip-backward" : "media-skip-forward"
        text: skip.label
        Accessible.description: skip.listed ? "" : skip.QQC2.ToolTip.text
        onClicked: skip.back ? skip.host.daemon.act("Previous", [skip.host.name], "Playlists1") : skip.host.daemon.act("Next", [skip.host.name], "Playlists1")
    }
}
