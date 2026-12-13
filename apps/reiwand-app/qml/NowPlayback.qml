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
        App.act("Stop", [output], "Playlists1", () => applicationWindow().showPassiveNotification(App.tr("The rotation of “%1” stopped.", was.name), "long", App.tr("Resume"), () => App.act("Start", [was.uid, output], "Playlists1")));
    }

    label: App.tr("Playback")

    ControlButton {
        first: true
        visible: !!bar.playlist
        icon: "skip-back"
        text: App.tr("Previous")
        onClicked: App.act("Previous", [bar.screen], "Playlists1")
    }

    ControlButton {
        id: pause

        first: !bar.playlist
        icon: bar.paused ? "play-fill" : "pause-fill"
        text: bar.paused ? App.tr("Resume") : App.tr("Pause")
        onClicked: App.act("SetPaused", [!bar.paused])
    }

    ControlButton {
        visible: !!bar.playlist
        icon: "skip-forward"
        text: App.tr("Next")
        onClicked: App.act("Next", [bar.screen], "Playlists1")
    }

    ControlButton {
        id: stopper

        visible: !!bar.playlist
        icon: "stop"
        text: App.tr("Pause the list")
        onClicked: bar.stop()
    }

    NowVolume {
        visible: (bar.info.sound ?? "") !== ""
    }
}
