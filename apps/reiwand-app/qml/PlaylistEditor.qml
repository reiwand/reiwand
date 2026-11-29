import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

FocusScope {
    id: editor

    required property var page
    required property var playlist
    readonly property string uid: playlist.uid ?? ""
    readonly property var presets: ["10m", "30m", "1h", "1d"]
    readonly property int preset: presets.indexOf(String(playlist.rules ? playlist.rules.interval : ""))
    readonly property var running: (playlist.outputs ?? []).length > 0
    readonly property var sources: playlist.sources ?? []
    readonly property int handAt: sources.findIndex(source => source.kind === "hand")
    readonly property int first: sources.slice(0, Math.max(0, handAt)).reduce((sum, source) => sum + source.count, 0)
    readonly property bool manual: sources.length > 0 ? handAt >= 0 : playlist.query === null || playlist.query === undefined
    readonly property var shownNow: (playlist.outputs ?? []).map(output => (editor.page.screens[output] ?? {}).item ?? "")
    property var items: []
    readonly property alias rows: rows
    readonly property alias interval: interval
    readonly property alias wallpapers: wallpapers
    readonly property alias list: list
    readonly property alias more: more
    readonly property var hints: [{
            "keys": ["up", "down"],
            "text": App.tr("Move around")
        }, {
            "keys": ["left", "right"],
            "text": App.tr("Change")
        }, {
            "keys": ["Esc"],
            "text": App.tr("Back")
        }]
    readonly property list<QtObject> actions: [
        Kirigami.Action {
            visible: editor.running
            icon.name: "clock"
            text: editor.page.shelf.note(editor.playlist)
            enabled: false
        },
        Kirigami.Action {
            visible: editor.running
            icon.name: "pause-fill"
            text: App.tr("Pause the list")
            onTriggered: editor.stop(true)
        },
        Kirigami.Action {
            visible: editor.running
            text: App.tr("Stop")
            onTriggered: editor.stop(false)
        }
    ]

    function load() {
        if (uid !== "")
            App.query("Get", [uid, first, 500], "Playlists1", reply => editor && reply.playlist.uid === editor.uid && editor.fill(reply.items.slice(0, editor.handAt < 0 ? reply.items.length : editor.sources[editor.handAt].count)));
    }

    function fill(list) {
        items = list;
        editor.list.chosen = [];
        const missing = list.filter(item => !item.thumb).map(item => item.uid);
        if (missing.length > 0)
            App.query("RequestThumbnails", [missing, 256], "Library1", reply => editor && (editor.items = editor.items.map(item => item.thumb || !reply[0][item.uid] ? item : Object.assign({}, item, {
                                "thumb": reply[0][item.uid]
                            }))));
    }

    function stop(again) {
        const was = playlist;
        (was.outputs ?? []).forEach(output => App.act("Stop", [output], "Playlists1"));
        if (again)
            applicationWindow().showPassiveNotification(App.tr("The rotation of “%1” stopped.", was.name), "long", App.tr("Resume"), () => was.outputs.forEach(output => App.act("Start", [was.uid, output], "Playlists1")));
    }

    function edit(member, args, done) {
        App.act(member, [uid].concat(args), "Playlists1", done ?? null, error => {
            if (!editor || error.name !== App.conflict)
                return;
            applicationWindow().showPassiveNotification(App.tr("The playlist changed meanwhile; it was reloaded."));
            editor.load();
        });
    }

    function rule(key, value) {
        App.act("SetRule", [uid, key, value], "Playlists1");
    }

    function enter() {
        rows.children[0].forceActiveFocus(Qt.TabFocusReason);
    }

    onUidChanged: load()
    onVisibleChanged: visible && Qt.callLater(() => editor && editor.enter())

    Connections {
        target: App.backend

        function onChanged(topic) {
            if (topic === "playlists")
                editor.load();
        }
    }

    QQC2.ScrollView {
        anchors.fill: parent
        contentWidth: availableWidth
        visible: editor.page.level === ""

        ListRows {
            id: rows

            ListRow {
                text: App.tr("Name")
                kind: "field"
                fieldText: editor.playlist.name ?? ""
                onEdited: text => text.trim() !== "" && App.act("Rename", [editor.uid, text.trim()], "Playlists1")
            }

            ListRow {
                id: interval

                text: App.tr("Changes every")
                kind: "choice"
                options: [App.tr("10 min"), App.tr("30 min"), App.tr("1 h"), App.tr("Every day"), editor.preset < 0 ? editor.page.shelf.every(editor.playlist.rules ? editor.playlist.rules.interval : "") : App.tr("Other…")]
                current: editor.preset < 0 ? 4 : editor.preset
                explain: App.tr("How often it moves to the next wallpaper. “Other…”, at the end, takes seconds, minutes or hours.")
                onChosen: index => index < 4 ? editor.rule("interval", editor.presets[index]) : other.open()
            }

            ListRow {
                visible: App.outputs.length > 1
                text: App.tr("Which screen")
                kind: "choice"
                options: App.outputs.map(name => App.screen(name))
                current: Math.max(0, App.outputs.indexOf((editor.playlist.outputs ?? [])[0] ?? editor.page.target))
                onChosen: index => App.act("Start", [editor.uid, App.outputs[index]], "Playlists1")
            }

            PlaylistSources {
                width: parent.width
                editor: editor
            }

            ListRow {
                id: wallpapers

                visible: editor.manual
                text: editor.sources.length > 1 ? App.tr("Chosen by hand") : App.tr("Wallpapers")
                kind: "expand"
                note: String(editor.handAt >= 0 ? editor.sources[editor.handAt].count : (editor.playlist.count ?? 0)) + " · " + (editor.manual ? App.tr("Drag to change the order") : App.tr("Chosen by its search"))
            }

            PlaylistWallpapers {
                id: list

                editor: editor
                width: parent.width
                visible: wallpapers.open && editor.manual
                onOtherAdded: folder.open()
            }

            ListRow {
                text: App.tr("More")
                kind: "page"
                note: App.tr("History, search, rules and removing the list")
                onOpened: editor.page.level = "more"
            }
        }
    }

    PlaylistMore {
        id: more

        anchors.fill: parent
        visible: editor.page.level === "more"
        page: editor.page
        playlist: editor.playlist
    }

    PlaylistOther {
        id: other

        editor: editor
    }

    Chooser {
        id: folder

        mode: Chooser.Folder
        onAccepted: App.act("AddFolder", [editor.uid, App.path(selectedFolder), false], "Playlists1", reply => applicationWindow().showPassiveNotification(App.tr("The folder has %1 pictures and videos", reply[0])))
    }
}
