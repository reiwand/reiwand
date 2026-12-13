import QtQuick
import io.github.reiwand.app

QtObject {
    id: fades

    required property var preview
    required property var dim
    property alias opening: opening
    property alias leaving: leaving
    property alias ending: ending
    property alias idle: idleTimer
    property alias reading: reading
    property alias answer: answer
    property bool applying: false

    readonly property Timer idleTimer: Timer {
        id: idleTimer

        interval: fades.preview.quiet
        onTriggered: fades.preview.press(Qt.Key_Escape)
    }

    readonly property Timer waiting: Timer {
        id: waiting

        interval: PreviewLook.wait
        running: !fades.preview.began && !fades.preview.warm.resting
        onTriggered: fades.preview.fail({})
    }

    readonly property NumberAnimation inAnim: NumberAnimation {
        id: opening

        target: fades.dim
        property: "shade"
        from: 0
        to: 1
        duration: fades.preview.calm ? 0 : PreviewLook.appear
        easing.type: Easing.OutCubic
    }

    readonly property NumberAnimation outAnim: NumberAnimation {
        id: leaving

        target: fades.dim
        property: "shade"
        to: 0
        duration: fades.preview.calm ? 0 : PreviewLook.leave
        easing.type: Easing.OutCubic
        onStarted: ending.restart()
        onFinished: fades.end()
    }

    readonly property Timer endTimer: Timer {
        id: ending

        interval: PreviewLook.leave + 100
        onTriggered: fades.end()
    }

    function rest() {
        idleTimer.stop();
        reading.stop();
        if (preview.quiet > 0 && !preview.closing && !preview.warm.resting && !preview.touching)
            (preview.mode === "normal" ? idleTimer : reading).start();
    }

    function apply() {
        const at = preview.warm.round;
        applying = true;
        answer.restart();
        preview.log = preview.log.concat(['BrowseApply ["' + preview.output + '",""]']);
        App.query("BrowseApply", [preview.output, ""], "Playlists1", reply => {
            if (!fades || preview.warm.round !== at)
                return;
            fades.settle();
            preview.take(reply);
        }, error => {
            if (!fades || preview.warm.round !== at)
                return;
            fades.settle();
            preview.fail(error);
        });
    }

    function drop() {
        App.query("BrowseCancel", [preview.output], "Playlists1", () => {}, () => {});
        preview.finish(0);
    }

    function settle() {
        applying = false;
        answer.stop();
        gone.stop();
    }

    readonly property Timer readTimer: Timer {
        id: reading

        interval: PreviewLook.read
        onTriggered: fades.preview.press(Qt.Key_Escape)
    }

    readonly property Timer answerTimer: Timer {
        id: answer

        interval: PreviewLook.wait
        onTriggered: {
            fades.applying = false;
            fades.preview.failure = App.tr("The wallpaper service did not answer, so the wallpaper may not have changed.");
            gone.restart();
        }
    }

    readonly property Timer goneTimer: Timer {
        id: gone

        interval: PreviewLook.rest
        onTriggered: fades.preview.finish(0)
    }

    readonly property Connections answered: Connections {
        function onClosingChanged() {
            fades.settle();
        }

        function onFailureChanged() {
            if (fades.preview.failure === "")
                return;
            if (fades.applying)
                fades.settle();
            fades.rest();
        }

        target: fades.preview
    }

    function end() {
        ending.stop();
        if (!preview.closing)
            return;
        preview.left === 0 ? preview.warm.rest() : Qt.exit(preview.left);
    }
}
