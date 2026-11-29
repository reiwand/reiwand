import QtQuick
import io.github.reiwand.app

Row {
    id: line

    required property string screen
    required property var playlist
    // Previous, Next and Pause only where lists are chosen and steered: the library and the lists.
    property bool steering: false
    // The width its lines may take from the right edge, the content column's (from the now block): they
    // wrap there and never reach the menu.
    property real room: parent && parent.room !== undefined ? parent.room : 0
    property real now: Date.now() / 1000
    readonly property real remaining: playlist && playlist.next_at ? playlist.next_at - now : -1

    function when() {
        // It says what it is: the list that rotates the wallpapers on the desktop.
        if (remaining < 0)
            return App.tr("Rotating on your desktop: the list “%1”", playlist ? playlist.name : "");
        const minutes = Math.max(1, Math.ceil(remaining / 60));
        const span = minutes < 90 ? App.tr("%1 min", minutes) : App.tr("%1 h", Math.round(minutes / 60));
        return App.tr("Rotating on your desktop: the list “%1” · next in %2", playlist.name, span);
    }

    function stop() {
        const was = playlist;
        const output = screen;
        App.act("Stop", [output], "Playlists1", () => applicationWindow().showPassiveNotification(App.tr("The rotation of “%1” stopped.", was.name), "long", App.tr("Resume"), () => App.act("Start", [was.uid, output], "Playlists1")));
    }

    spacing: Look.e3
    visible: !!playlist
    layoutDirection: Qt.RightToLeft

    Timer {
        interval: 60000
        repeat: true
        running: line.visible && line.Window.window !== null && line.Window.window.visible
        triggeredOnStart: true
        onTriggered: line.now = Date.now() / 1000
    }

    ControlButtons {
        id: steer

        visible: line.steering
        label: App.tr("The list that rotates")

        ControlButton {
            first: true
            icon: "skip-back"
            text: App.tr("Previous")
            onClicked: App.act("Previous", [line.screen], "Playlists1")
        }

        ControlButton {
            icon: "skip-forward"
            text: App.tr("Next")
            onClicked: App.act("Next", [line.screen], "Playlists1")
        }

        ControlButton {
            icon: "pause-fill"
            text: App.tr("Pause the list")
            onClicked: line.stop()
        }
    }

    StatusLine {
        anchors.verticalCenter: parent.verticalCenter
        wrap: line.room > 0 ? line.room - (steer.visible ? steer.implicitWidth + line.spacing : 0) : 0
        align: Text.AlignRight
        icon: "playlist"
        text: line.when()
    }
}
