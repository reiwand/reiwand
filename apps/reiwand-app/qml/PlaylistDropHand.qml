import QtQuick
import io.github.reiwand.app

OptionMenu {
    id: menu

    required property var sources
    property int index: -1
    readonly property var source: sources.list[index] ?? ({})

    function ask(at, button) {
        index = at;
        opener = button;
        open();
    }

    function forget() {
        const editor = sources.editor;
        const uid = editor.uid;
        const at = index;
        const weight = source.weight;
        const name = editor.playlist.name ?? "";
        editor.edit("ForgetSource", [at], reply => told(reply[0] ?? [], uid, at, weight, name));
    }

    function told(uids, uid, at, weight, name) {
        applicationWindow().showPassiveNotification(App.tr("“Chosen by hand” and its %1 wallpapers were removed from “%2”.", uids.length, name), "long", App.tr("Undo"), () => App.act("AddSource", [uid, "hand", "", weight], "Playlists1", added => {
                App.act("AddItems", [uid, uids], "Playlists1");
                App.act("MoveSource", [uid, added[0], at], "Playlists1");
            }));
    }

    title: App.tr("Remove “Chosen by hand”")
    width: Look.smallPanel * 1.3
    options: [
        {
            "text": App.tr("Keep its wallpapers"),
            "icon": "x",
            "note": App.tr("they come back if you add it again")
        },
        {
            "text": App.tr("Forget its %1 wallpapers", menu.source.count ?? 0),
            "icon": "trash",
            "note": App.tr("you can undo it")
        }
    ]
    onChosen: chosen => chosen === 0 ? sources.editor.edit("RemoveSource", [index]) : forget()
}
