import QtQuick
import io.github.reiwand.app

Column {
    id: line

    required property string screen
    required property var playlist
    property real room: parent && parent.room !== undefined ? parent.room : 0
    property real now: Date.now() / 1000
    readonly property real remaining: playlist && playlist.next_at ? playlist.next_at - now : -1
    readonly property alias list: list

    function span() {
        const minutes = Math.max(1, Math.ceil(remaining / 60));
        return minutes < 90 ? App.tr("%1 min", minutes) : App.tr("%1 h", Math.round(minutes / 60));
    }

    function when() {
        if (remaining < 0)
            return App.tr("Rotating on your desktop: the list “%1”", playlist ? playlist.name : "");
        return App.tr("Rotating on your desktop: the list “%1” · next in %2", playlist.name, span());
    }

    function brief() {
        if (!playlist || !(playlist.count > 0))
            return App.tr("List “%1”", playlist ? playlist.name : "");
        return App.tr("List “%1” · %2 of %3", playlist.name, playlist.position + 1, playlist.count);
    }

    function open() {
        const host = applicationWindow();
        const page = host.pageStack.currentItem;
        if (page && page.playlists !== undefined && page.opened !== undefined)
            page.opened = line.playlist.uid;
        else
            host.showPage(1, {
                "opened": line.playlist.uid
            });
    }

    visible: !!playlist

    Timer {
        interval: 60000
        repeat: true
        running: line.visible && line.Window.window !== null && line.Window.window.visible
        triggeredOnStart: true
        onTriggered: line.now = Date.now() / 1000
    }

    ControlButtons {
        anchors.right: parent.right

        ControlButton {
            id: list

            first: true
            icon: "playlist"
            text: line.when()
            onClicked: line.open()

            Text {
                width: line.room > 0 ? Math.max(Look.e6, Math.min(implicitWidth, line.room - Look.line * 2 - (Look.e4 * 2 - Look.e1) - Look.icon - Look.e2)) : implicitWidth
                text: line.brief()
                elide: Text.ElideMiddle
                font.family: Look.textFont
                font.pixelSize: Look.tBody
                font.weight: Font.Medium
                color: Look.frost
            }
        }
    }
}
