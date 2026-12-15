import QtQuick
import io.github.reiwand.app

Item {
    id: light

    required property var slider
    property bool keys: false
    property bool over: false
    readonly property bool lit: hover.hovered || over || keys
    readonly property alias pill: pill
    property real turned: 0

    function turn(delta) {
        turned += delta;
        for (; Math.abs(turned) >= 120; turned -= Math.sign(turned) * 120)
            turned > 0 ? slider.increase() : slider.decrease();
        slider.moved();
    }

    HoverHandler {
        id: hover
    }

    WheelHandler {
        target: null
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: event => {
            const delta = event.angleDelta.y !== 0 ? event.angleDelta.y : -event.angleDelta.x;
            light.turn(event.inverted ? -delta : delta);
            event.accepted = true;
        }
    }

    Rectangle {
        id: pill

        anchors.fill: parent
        anchors.margins: Look.e1
        visible: light.lit
        radius: height / 2
        color: Qt.rgba(Look.frost.r, Look.frost.g, Look.frost.b, 0.1)
        border.width: Look.ring
        border.color: Look.night
    }
}
