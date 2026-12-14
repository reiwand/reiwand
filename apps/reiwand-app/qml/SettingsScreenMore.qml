import QtQuick
import io.github.reiwand.app

FocusScope {
    id: part

    required property var page
    readonly property bool several: page.outputs.length > 1

    implicitHeight: rows.height

    ListRows {
        id: rows

        Repeater {
            model: [part.page.output].concat(part.several ? [""] : [])

            OutputRow {
                required property string modelData

                width: parent.width
                daemon: App
                name: modelData
                info: (App.state.outputs ?? {})[modelData] ?? {}
                playlists: part.page.playlists
            }
        }
    }
}
