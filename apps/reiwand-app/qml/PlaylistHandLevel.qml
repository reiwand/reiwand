import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

FocusScope {
    id: level

    required property var editor
    required property var sources
    readonly property alias list: list
    readonly property alias heading: heading
    readonly property alias rows: rows
    readonly property alias nothing: nothing
    readonly property int count: editor.handAt >= 0 ? editor.sources[editor.handAt].count : (editor.playlist.count ?? 0)

    function enter() {
        heading.forceActiveFocus(Qt.TabFocusReason);
    }

    onVisibleChanged: visible ? Qt.callLater(() => level && level.enter()) : Qt.callLater(() => level && level.sources.focusHand())

    QQC2.ScrollView {
        anchors.fill: parent
        contentWidth: availableWidth

        ListRows {
            id: rows

            ListRow {
                id: heading

                text: level.editor.sources.length > 1 ? App.tr("Chosen by hand") : App.tr("Wallpapers")
                note: level.count === 0 ? App.tr("Empty") : String(level.count) + " · " + App.tr("Drag to change the order")
            }

            Item {
                width: parent.width
                height: nothing.height + Look.e4
                visible: level.count === 0

                Empty {
                    id: nothing

                    x: Look.rowSide
                    small: true
                    title: App.tr("Nothing chosen by hand yet")
                    text: App.tr("Add wallpapers from your library with “Add wallpapers…” below; they show here in the order you give them.")
                }
            }

            Item {
                id: spot

                width: parent.width
                height: list.parent === spot ? list.height : 0
            }
        }
    }

    PlaylistWallpapers {
        id: list

        parent: level.editor.solo && level.editor.page.level === "" ? level.editor.spot : spot
        editor: level.editor
        width: parent ? parent.width : 0
    }
}
