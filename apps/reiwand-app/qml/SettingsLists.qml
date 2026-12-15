import QtQuick
import io.github.reiwand.app

FocusScope {
    id: part

    required property var page

    implicitHeight: rows.height

    ListRows {
        id: rows

        Repeater {
            model: part.page.outputs

            ListRow {
                required property string modelData
                readonly property var playing: ((App.state.outputs ?? {})[modelData] ?? {}).playlist ?? null

                objectName: "dynamic"
                width: parent.width
                text: part.page.outputs.length > 1 ? modelData : App.tr("List that plays")
                kind: "choice"
                options: [App.tr("No list")].concat(part.page.playlists.map(list => list.name))
                current: playing ? 1 + part.page.playlists.findIndex(list => list.uid === playing.uid) : 0
                onChosen: index => index > 0 ? App.act("Start", [part.page.playlists[index - 1].uid, modelData], "Playlists1") : App.act("Stop", [modelData], "Playlists1")
            }
        }
    }
}
