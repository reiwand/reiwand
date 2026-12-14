import QtQuick
import io.github.reiwand.app

// Rows that scroll past the top or bottom edge fade out instead of being cut through a line of letters.
Item {
    id: fade

    required property Flickable scroll
    // The box that is faded, a sibling of this item: the Flickable itself or the ScrollView around it.
    property Item area: scroll
    readonly property real gap: Math.max(0, scroll.contentHeight - scroll.height - scroll.contentY)

    x: area.x
    y: area.y
    width: area.width - Look.e4
    height: area.height
    enabled: false

    Rectangle {
        width: parent.width
        height: Look.e6
        visible: fade.scroll.contentY > 1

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
        visible: fade.gap > 1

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
