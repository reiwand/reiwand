import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.Menu {
    id: menu

    signal picked(string direction)

    title: App.tr("Follow the pointer")

    Repeater {
        model: [["x", App.tr("Horizontal position")], ["y", App.tr("Vertical position")], ["inside", App.tr("Over the screen")], ["speed", App.tr("Speed")]]

        delegate: QQC2.MenuItem {
            required property var modelData

            text: modelData[1]
            onTriggered: menu.picked(modelData[0])
        }
    }
}
