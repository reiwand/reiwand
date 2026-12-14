import QtQuick
import QtQuick.Layouts
import "../look"

ColumnLayout {
    id: rows

    required property var daemon
    required property var names

    spacing: Look.e3

    Repeater {
        model: rows.names

        delegate: ScreenRow {
            required property string modelData

            Layout.fillWidth: true
            daemon: rows.daemon
            name: modelData
            single: rows.names.length === 1
            info: (rows.daemon.current.outputs ?? {})[modelData] ?? {}
        }
    }
}
