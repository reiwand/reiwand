import QtQuick
import QtQuick.Layouts
import "../look"

Rectangle {
    id: toast

    property string text

    visible: text !== ""
    implicitHeight: words.implicitHeight + 2 * Look.e2
    radius: Look.radius
    color: Look.nightHigh
    border.width: Look.line
    border.color: Look.nightLine

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: Look.e3
        anchors.rightMargin: Look.e3
        spacing: Look.e2

        Glyph {
            name: "warning"
            tone: Look.coral
        }

        Words {
            id: words

            Layout.fillWidth: true
            text: toast.text
            font.pixelSize: Look.tFoot
            wrapMode: Text.Wrap
        }
    }
}
