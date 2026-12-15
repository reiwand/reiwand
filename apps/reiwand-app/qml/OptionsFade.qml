import QtQuick
import io.github.reiwand.app

Item {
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
    readonly property bool above: !!scroller && scroller.contentY > 1 && scroller.mapToItem(seat, 0, 0).y <= 1

    x: seat.x
    y: seat.y
    width: seat.width
    height: seat.height
    enabled: false

    Rectangle {
        width: parent.width
        height: Look.e6
        visible: fade.above

        gradient: Gradient {
            GradientStop {
                position: 0
                color: Look.night
            }

            GradientStop {
                position: 1
                color: Qt.rgba(Look.night.r, Look.night.g, Look.night.b, 0)
            }
        }
    }

    Rectangle {
        y: parent.height - height
        width: parent.width
        height: Look.e6
        visible: fade.below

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
}
