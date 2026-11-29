import QtQuick
import QtQuick.Layouts
import "../look"

ColumnLayout {
    id: stats

    required property var host
    readonly property var pairs: host.reasons.stats(host.info, host.daemon.current)
    property bool open: false

    spacing: 0
    visible: pairs.length > 0

    Option {
        Layout.fillWidth: true
        Layout.leftMargin: -Look.e4
        Layout.rightMargin: -Look.e4
        glyph: "chart-bar"
        text: i18n("Statistics")
        more: true
        open: stats.open
        onClicked: stats.open = !stats.open
    }

    GridLayout {
        Layout.fillWidth: true
        columns: 2
        columnSpacing: Look.e3
        rowSpacing: Look.e1
        visible: stats.open

        Repeater {
            model: stats.open ? stats.pairs.reduce((all, pair) => all.concat(pair), []) : []

            delegate: Words {
                required property int index
                required property string modelData

                Layout.fillWidth: index % 2 === 1
                text: modelData
                soft: index % 2 === 0
                font.pixelSize: Look.tFoot
                wrapMode: index % 2 === 1 ? Text.Wrap : Text.NoWrap
            }
        }
    }
}
