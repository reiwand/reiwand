import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.CheckBox {
    id: box

    required property var page
    required property var script

    text: App.tr("Show what it returns on the same frame")
    Layout.fillWidth: true
    contentItem: QQC2.Label {
        text: box.text
        wrapMode: Text.Wrap
        verticalAlignment: Text.AlignVCenter
        leftPadding: box.indicator.width + box.spacing
    }
    checked: script.applies === "same_frame"
    QQC2.ToolTip.text: App.tr("The frame waits for the script, up to 10 ms while shown, so it shows what the script returned for that frame")
    QQC2.ToolTip.visible: hovered
    onToggled: page.run("set", {
            "pointer": script.pointer + "/applies",
            "value": checked ? "same_frame" : "next_frame"
        })
}
