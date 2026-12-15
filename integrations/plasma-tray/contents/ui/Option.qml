import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import "../look"

T.AbstractButton {
    id: option

    property string glyph
    property var keys: []
    property string weight: "regular"
    property bool more: false
    property bool open: false
    readonly property color ink: enabled ? Look.frost : Look.mistLow

    implicitWidth: row.implicitWidth
    implicitHeight: Math.max(Look.optionHeight, row.implicitHeight + Look.e3)
    leftPadding: Look.e4
    rightPadding: Look.e4
    focusPolicy: Qt.StrongFocus
    Accessible.name: text
    Accessible.role: Accessible.Button

    background: Rectangle {
        color: option.enabled && (option.hovered || option.visualFocus || option.down) ? Look.nightHigh : "transparent"

        Ring {
            visible: option.visualFocus
            anchors.margins: Look.ring
        }
    }

    contentItem: RowLayout {
        id: row

        spacing: Look.e3

        Glyph {
            name: option.glyph
            weight: option.weight
            tone: option.enabled ? Look.mist : Look.mistLow
        }

        Words {
            Layout.fillWidth: true
            text: option.text
            color: option.ink
            font.weight: Font.Medium
            wrapMode: Text.Wrap
        }

        Row {
            visible: option.keys.length > 0
            spacing: Look.e1
            Accessible.ignored: true

            Repeater {
                model: option.keys

                delegate: Rectangle {
                    required property string modelData

                    width: Math.max(Look.keyWidth, cap.implicitWidth + Look.e2 * 2)
                    height: Look.keyHeight
                    radius: Look.keyRadius
                    color: Look.nightHigh
                    border.width: Look.line
                    border.color: Look.nightLine

                    Words {
                        id: cap

                        anchors.centerIn: parent
                        text: parent.modelData
                        color: option.enabled ? Look.frost : Look.mistLow
                        font.pixelSize: Look.tKey
                        font.weight: Font.DemiBold
                    }
                }
            }
        }

        Glyph {
            visible: option.more
            name: option.open ? "caret-down" : "caret-right"
            tone: Look.mist
        }
    }
}
