import QtQuick
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Kirigami.Page {
    id: page

    property string query
    property var playlists: []
    property var pictures: ({})
    property string error
    property bool loaded: false
    property int kind: 0
    property string opened
    property string level
    property string target: App.outputs.length > 0 ? App.outputs[0] : ""
    readonly property var screens: App.state.outputs ?? {}
    readonly property var running: playlists.filter(p => p.outputs.length > 0)
    readonly property var shown: kind === 1 ? running : playlists
    readonly property var playlist: playlists.find(p => p.uid === opened) ?? null
    readonly property string skeleton: playlist ? "options" : ""
    readonly property var route: playlist ? [App.tr("Lists"), playlist.name].concat(level === "more" ? [App.tr("Rules and history")] : level === "times" ? [App.tr("Fixed times")] : level === "hand" ? [editor.hand.heading.text] : []) : []
    readonly property real bandLow: playlist ? 0 : shelf.low
    readonly property real bandHigh: bandLow
    property rect band
    property rect upper
    readonly property var keyHints: playlist ? editor.hints : shelf.hints
    readonly property bool backHinted: !(playlist && editor.choosing)
    readonly property alias shelf: shelf
    readonly property alias editor: editor
    readonly property alias creator: creator

    function load() {
        App.query("List", [], "Playlists1", reply => {
            if (!page)
                return;
            page.playlists = reply.playlists;
            page.error = "";
            page.loaded = true;
            reply.playlists.forEach(p => page.cover(p.uid));
        }, error => page && (page.error = Faults.said(error)));
    }

    function cover(uid) {
        App.query("Get", [uid, 0, 4], "Playlists1", reply => {
            if (!page)
                return;
            const next = Object.assign({}, page.pictures);
            next[uid] = reply.items.filter(item => !!item.thumb).map(item => "file://" + item.thumb);
            page.pictures = next;
        });
    }

    function next(p) {
        const on = (p.outputs ?? []).map(name => screens[name] && screens[name].playlist ? screens[name].playlist.next_at : null).filter(at => !!at);
        return on.length > 0 ? Math.min(...on) : 0;
    }

    function start(p) {
        const output = App.outputs.length > 1 ? target : "";
        App.act("Start", [p.uid, output], "Playlists1");
    }

    function runs(p) {
        const on = p ? p.outputs ?? [] : [];
        return App.outputs.length > 1 ? on.includes(target) : on.length > 0;
    }

    function pause(p) {
        const outputs = App.outputs.length > 1 ? [target] : p.outputs ?? [];
        outputs.forEach(output => App.act("Stop", [output], "Playlists1"));
        applicationWindow().showPassiveNotification(App.tr("The rotation of “%1” stopped.", p.name), "long", App.tr("Undo"), () => outputs.forEach(output => App.act("Start", [p.uid, App.outputs.length > 1 ? output : ""], "Playlists1")));
    }

    function act(p) {
        runs(p) ? pause(p) : start(p);
    }

    function remove(p, done, failed) {
        const back = removal.restore;
        removal.take(p, uids => {
            if (!page)
                return;
            page.routeBack();
            applicationWindow().showPassiveNotification(App.tr("The list “%1” was removed.", p.name), "long", App.tr("Undo"), () => back(p, uids));
            if (done)
                done(uids);
        }, failed);
    }

    function keys() {
        check.keys();
    }

    function exercise() {
        check.exercise();
    }

    function routeBack() {
        if (level !== "")
            return level = "";
        const was = shown.findIndex(p => p.uid === opened);
        opened = "";
        if (was >= 0)
            shelf.covers.currentIndex = was;
        Qt.callLater(() => page && shelf.forceActiveFocus());
    }

    title: playlist ? playlist.name : App.tr("Lists")
    padding: 0
    background: null
    Component.onCompleted: {
        load();
        if (query)
            creator.open();
    }

    Connections {
        target: App.backend

        function onChanged(topic) {
            if (topic === "playlists")
                page.load();
        }
    }

    PlaylistsShelf {
        id: shelf

        visible: !page.playlist
        x: page.bandLow > 0 ? page.band.x : 0
        y: page.bandLow > 0 ? page.band.y : 0
        width: page.bandLow > 0 ? page.band.width : page.width
        height: page.bandLow > 0 ? page.band.height : page.height
        page: page
        focus: !page.playlist
    }

    PlaylistEditor {
        id: editor

        visible: !!page.playlist
        anchors.fill: parent
        page: page
        playlist: page.playlist ?? ({})
    }

    PlaylistNew {
        id: creator

        page: page
    }

    PlaylistRemove {
        id: removal
    }

    PlaylistsCheck {
        id: check

        page: page
    }
}
