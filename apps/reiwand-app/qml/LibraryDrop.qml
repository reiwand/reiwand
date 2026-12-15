import QtQuick
import io.github.reiwand.app

DropArea {
    required property var tools

    keys: ["text/uri-list"]
    onDropped: drop => {
        const paths = drop.urls.map(url => App.path(url)).filter(p => p);
        tools.dialogs.importer.bring(paths);
    }

    Rectangle {
        anchors.fill: parent
        visible: parent.containsDrag
        color: Look.nightHigh
        opacity: 0.94

        Empty {
            anchors.centerIn: parent
            title: App.tr("Drop to add them to your library")
            text: App.tr("Pictures, videos, scenes or a whole folder. They are copied into your library.")
        }
    }
}
