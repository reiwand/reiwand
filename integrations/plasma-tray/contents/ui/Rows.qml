import QtQuick
import QtQuick.Layouts
import "../look"

ColumnLayout {
    id: rows

    required property var daemon
    required property var names
    readonly property bool single: names.length === 1
    default property alias middle: middle.data

    spacing: Look.e3

    Repeater {
        id: screens

        model: rows.names

        delegate: ScreenRow {
            required property string modelData

            Layout.fillWidth: true
            daemon: rows.daemon
            name: modelData
            single: rows.single
            info: (rows.daemon.current.outputs ?? {})[modelData] ?? {}
        }
    }

    ColumnLayout {
        id: middle

        Layout.fillWidth: true
        spacing: 0
    }

    Repeater {
        model: rows.names

        delegate: ColumnLayout {
            id: below

            required property string modelData
            required property int index
            readonly property var row: screens.count > index ? screens.itemAt(index) : null

            Layout.fillWidth: true
            spacing: Look.e1

            Words {
                Layout.fillWidth: true
                Layout.leftMargin: rows.single ? Look.e4 : 0
                visible: !rows.single && notes.item !== null && notes.item.visible
                text: rows.daemon.screen(below.modelData)
                soft: true
                font.pixelSize: Look.tFoot
                font.weight: Font.DemiBold
            }

            Loader {
                id: notes

                Layout.fillWidth: true
                Layout.leftMargin: rows.single ? Look.e4 : 0
                Layout.rightMargin: rows.single ? Look.e4 : 0
                Layout.preferredHeight: item !== null && item.visible ? item.implicitHeight : 0
                active: below.row !== null

                sourceComponent: Notes {
                    host: below.row
                }
            }

            Permits {
                Layout.fillWidth: true
                daemon: rows.daemon
                inputs: rows.daemon.inputs
                output: below.modelData
            }
        }
    }
}
