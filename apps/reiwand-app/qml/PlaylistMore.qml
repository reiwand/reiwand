import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.ScrollView {
    id: more

    required property var page
    required property var playlist
    readonly property string uid: playlist.uid ?? ""
    readonly property bool manual: playlist.query === null || playlist.query === undefined
    readonly property var query: playlist.query ?? null
    readonly property bool mixed: (playlist.sources ?? []).length > 1
    property int matches: -1
    readonly property alias rows: rows
    readonly property alias rules: rules

    function count() {
        if (manual)
            return;
        const query = more.query;
        App.query("Search", [query, 0, 0], "Library1", reply => more && more.query === query && (more.matches = reply.total), () => more && (more.matches = -1));
    }

    function enter() {
        const first = item => !item.visible ? null : item.lit !== undefined ? item : Array.from(item.children).map(first).find(found => found) ?? null;
        first(rows)?.forceActiveFocus(Qt.TabFocusReason);
    }

    signal departed

    onVisibleChanged: visible ? Qt.callLater(() => more && more.enter()) : Qt.callLater(() => more && more.departed())
    onQueryChanged: count()
    contentWidth: availableWidth
    Component.onCompleted: count()

    ListRows {
        id: rows

        Section {
            text: App.tr("What it shows")
        }

        ListRow {
            visible: !more.mixed
            text: App.tr("Pick wallpapers by search")
            kind: "field"
            fieldText: more.playlist.query ?? ""
            note: more.manual ? App.tr("None: you pick them by hand") : more.matches >= 0 ? App.tr("Matches: %1", more.matches) : ""
            onEdited: text => App.act("SetQuery", [more.uid, text.trim()], "Playlists1")
        }

        ListRow {
            visible: !more.manual && !more.mixed
            text: App.tr("Make manual")
            kind: "page"
            onOpened: App.act("SetQuery", [more.uid, ""], "Playlists1")
        }

        PlaylistRules {
            id: rules

            width: parent.width
            playlist: more.playlist
        }

        Section {
            text: App.tr("The list")
        }

        PlaylistHistory {
            width: parent.width
            active: more.visible
        }

        ListRow {
            text: App.tr("Remove the list")
            note: App.tr("You can undo it right after")
            words: [{
                    "text": App.tr("Remove"),
                    "icon": "trash",
                    "tone": "coral"
                }]
            onWorded: more.page.remove(more.playlist)
        }
    }
}
