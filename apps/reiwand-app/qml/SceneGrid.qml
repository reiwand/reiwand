import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

GridLayout {
    id: grid

    function fitNames() {
        for (const item of children) {
            if (item.wrapMode === undefined || item.text === undefined || item.pressed !== undefined)
                continue;
            item.wrapMode = Text.Wrap;
            item.Layout.fillWidth = true;
            item.Layout.minimumWidth = Look.e7;
            item.Layout.preferredWidth = DeskLook.label;
            item.Layout.maximumWidth = DeskLook.label * 1.5;
        }
    }

    columns: 2
    Component.onCompleted: fitNames()
    onChildrenChanged: Qt.callLater(fitNames)
}
