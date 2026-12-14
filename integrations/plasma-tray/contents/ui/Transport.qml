import QtQuick
import QtQuick.Controls as QQC2

Command {
    id: transport

    property string label
    property string reason: ""
    off: reason !== ""

    quiet: true
    opacity: off ? 0.4 : 1
    text: ""
    Accessible.name: label
    Accessible.description: reason
    QQC2.ToolTip.visible: hovered
    QQC2.ToolTip.delay: 600
    QQC2.ToolTip.text: off ? reason : label
}
