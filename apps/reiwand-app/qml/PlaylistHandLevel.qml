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
                note: String(level.editor.handAt >= 0 ? level.editor.sources[level.editor.handAt].count : (level.editor.playlist.count ?? 0)) + " · " + App.tr("Drag to change the order")
            }

            PlaylistWallpapers {
                id: list

                editor: level.editor
                width: parent.width
            }
        }
    }
}
