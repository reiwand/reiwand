import QtQuick
import io.github.reiwand.app

ControlButtons {
    id: bar

    required property string screen
    required property var playlist
    required property var info
    readonly property bool paused: App.state.paused === true
    readonly property alias pause: pause
    readonly property alias stopper: stopper

    function stop() {
        const was = playlist;
        const output = screen;
        App.act("Stop", [output], "Playlists1", () => applicationWindow().showPassiveNotification(App.tr("The rotation of “%1” stopped.", was.name), "long", App.tr("Undo"), () => App.act("Start", [was.uid, output], "Playlists1")));
    }

    label: App.tr("Playback")

    ControlButton {
        first: true
        icon: "skip-back"
        tip: App.tr("Previous")
        off: !bar.playlist
        reason: App.tr("No list on this screen")
        onClicked: App.act("Previous", [bar.screen], "Playlists1")
    }

    ControlButton {
        id: pause

        icon: bar.paused ? "play-fill" : "pause-fill"
        tip: bar.paused ? App.tr("Resume") : App.tr("Pause")
        onClicked: App.act("SetPaused", [!bar.paused])
    }

    ControlButton {
        icon: "skip-forward"
        tip: App.tr("Next")
        off: !bar.playlist
        reason: App.tr("No list on this screen")
        onClicked: App.act("Next", [bar.screen], "Playlists1")
    }

    ControlButton {
        id: stopper

        icon: "stop-fill"
        text: App.tr("Stop the list")
        off: !bar.playlist
        reason: App.tr("No list on this screen")
        onClicked: bar.stop()
    }

    NowVolume {
        off: (bar.info.sound ?? "") === ""
        reason: App.tr("This wallpaper has no sound")
    }
}
