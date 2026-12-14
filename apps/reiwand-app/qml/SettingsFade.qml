import QtQuick
import io.github.reiwand.app

// Rows that scroll under the top edge fade out instead of being cut through a line of letters.
Rectangle {
    required property Flickable scroll

    x: scroll.x
    y: scroll.y
    width: scroll.width - Look.e4
    height: Look.e4
    visible: scroll.contentY > 0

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
