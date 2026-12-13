import QtQuick
import io.github.reiwand.app

Rectangle {
    id: fade

    required property Item seat
    readonly property Item scroller: {
        let found = null;
        let item = fade.Window.activeFocusItem;
        for (; item && item !== seat; item = item.parent)
            found = item instanceof Flickable ? item : found;
        return item === seat ? found : null;
    }
    readonly property bool below: !!scroller && scroller.mapToItem(seat, 0, scroller.contentHeight - scroller.contentY).y > seat.height + 1

    x: seat.x
    width: seat.width
    height: Look.e6
    y: seat.y + seat.height - height
    visible: below

    gradient: Gradient {
        GradientStop {
            position: 0
            color: Qt.rgba(Look.night.r, Look.night.g, Look.night.b, 0)
        }

        GradientStop {
            position: 1
            color: Look.night
        }
    }
}
