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

    function end() {
        ending.stop();
        if (!preview.closing)
            return;
        preview.left === 0 ? preview.warm.rest() : Qt.exit(preview.left);
    }
}
