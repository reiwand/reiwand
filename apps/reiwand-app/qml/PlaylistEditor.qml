import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

FocusScope {
    id: editor

    required property var page
    required property var playlist
    readonly property string uid: playlist.uid ?? ""
    readonly property var running: (playlist.outputs ?? []).length > 0
    readonly property var sources: playlist.sources ?? []
    readonly property int handAt: sources.findIndex(source => source.kind === "hand")
    readonly property int first: sources.slice(0, Math.max(0, handAt)).reduce((sum, source) => sum + source.count, 0)
    readonly property bool manual: sources.length > 0 ? handAt >= 0 : playlist.query === null || playlist.query === undefined
    readonly property bool bare: sources.length <= 1 && sources.every(source => source.kind === "hand") && (playlist.count ?? 0) === 0
    readonly property var shownNow: (playlist.outputs ?? []).map(output => (editor.page.screens[output] ?? {}).item ?? "")
    property var items: []
    readonly property alias rows: rows
    readonly property alias rotating: rotating
    readonly property alias interval: every.interval
    readonly property alias hand: hand
    readonly property alias list: hand.list
    readonly property alias more: more
    readonly property alias times: times
    readonly property alias timesRow: every.times
    readonly property alias moreRow: moreRow
    readonly property alias empty: empty
    readonly property bool choosing: page.level === "hand" && list.chosen.length > 0
    readonly property var hints: [{
            "keys": ["up", "down"],
            "text": App.tr("Move around")
        }, {
            "keys": ["left", "right"],
            "text": App.tr("Change")
        }, {
            "keys": ["Esc"],
            "text": choosing ? App.tr("Stop choosing") : App.tr("Back")
        }]
    function load() {
        if (uid !== "")
            App.query("Get", [uid, first, 500], "Playlists1", reply => editor && reply.playlist.uid === editor.uid && editor.fill(editor.list.take(reply)));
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

    function stop() {
        const was = playlist;
        (was.outputs ?? []).forEach(output => App.act("Stop", [output], "Playlists1"));
        applicationWindow().showPassiveNotification(App.tr("The rotation of “%1” stopped.", was.name), "long", App.tr("Undo"), () => was.outputs.forEach(output => App.act("Start", [was.uid, output], "Playlists1")));
    }

    function edit(member, args, done) {
        App.act(member, [uid].concat(args), "Playlists1", done ?? null, error => {
            if (!editor || error.name !== App.conflict)
                return;
            applicationWindow().showPassiveNotification(App.tr("The list changed meanwhile; it was reloaded."));
            editor.load();
        });
    }

    function enter() {
        name.forceActiveFocus(Qt.TabFocusReason);
        if (editor.page.creator.naming) {
            editor.page.creator.naming = false;
            name.rename();
        }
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
        id: main

        anchors.fill: parent
        contentWidth: availableWidth
        visible: editor.page.level === ""

        ListRows {
            id: rows

            ListRow {
                id: rotating

                text: editor.running ? App.tr("Rotating") : App.tr("Stopped")
                note: editor.running ? editor.page.shelf.note(editor.playlist) : ""
                words: [editor.running ? {
                        "text": App.tr("Stop the list"),
                        "icon": "stop-fill"
                    } : {
                        "text": App.trc("playlists", "Start"),
                        "icon": "play-fill"
                    }]
                onWorded: editor.running ? editor.stop() : editor.page.start(editor.playlist)
            }

            ListRow {
                id: name

                text: App.tr("Name")
                kind: "field"
                fieldText: editor.playlist.name ?? ""
                onEdited: text => text.trim() !== "" && App.act("Rename", [editor.uid, text.trim()], "Playlists1")
            }

            PlaylistEvery {
                id: every

                width: parent.width
                editor: editor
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
                id: section

                visible: !editor.bare
                width: parent.width
                editor: editor
                opener: editor.bare ? empty.source : section.adder
            }

            PlaylistEmpty {
                id: empty

                visible: editor.bare
                width: parent.width
                editor: editor
                sources: section
            }

            ListRow {
                id: moreRow

                text: App.tr("More")
                kind: "page"
                note: App.tr("History, search, rules and removing the list")
                onOpened: editor.page.level = "more"
            }
        }
    }

    PlaylistHandLevel {
        id: hand

        anchors.fill: parent
        visible: editor.page.level === "hand"
        editor: editor
        sources: section
    }

    PlaylistTimes {
        id: times

        anchors.fill: parent
        visible: editor.page.level === "times"
        playlist: editor.playlist
        onDeparted: editor.page.level === "" && every.times.forceActiveFocus(Qt.TabFocusReason)
    }

    PlaylistMore {
        id: more

        anchors.fill: parent
        visible: editor.page.level === "more"
        page: editor.page
        playlist: editor.playlist
        onDeparted: editor.page.level === "" && moreRow.forceActiveFocus(Qt.TabFocusReason)
    }

    SettingsFade {
        area: more.visible ? more : main
        scroll: area.contentItem
        visible: main.visible || more.visible
    }
}
