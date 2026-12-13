import QtQuick
import io.github.reiwand.app

SceneUnit {
    id: unit

    property bool seen: false
    default property alias content: load.sourceComponent

    onVisibleChanged: seen = seen || visible

    Loader {
        id: load

        anchors.fill: parent
        active: unit.seen
    }
}
