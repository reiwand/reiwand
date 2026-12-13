import QtQuick

WheelHandler {
    id: wheel

    property Item row
    property var first: null
    property real wheeled: 0
    readonly property bool turning: still.running
    readonly property Timer still: Timer {
        interval: 300
        onTriggered: wheel.wheeled = 0
    }

    signal moved

    function turn(dx, dy) {
        const delta = dy !== 0 ? dy : dx;
        if (delta === 0 || !row || row.count === 0)
            return;
        if (wheeled * delta < 0)
            wheeled = 0;
        wheeled += delta;
        still.restart();
        let moves = false;
        while (Math.abs(wheeled) >= 120) {
            const step = wheeled > 0 ? -1 : 1;
            wheeled += step * 120;
            row.currentIndex = Math.max(0, Math.min(row.count - 1, row.currentIndex + step));
            moves = true;
        }
        if (moves)
            moved();
    }

    target: null
    acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
    onWheel: event => (first && first(event.angleDelta.x, event.angleDelta.y)) || turn(event.angleDelta.x, event.angleDelta.y)
}
