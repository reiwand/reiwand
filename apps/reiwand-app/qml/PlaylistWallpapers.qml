import QtQuick
import io.github.reiwand.app

Sublist {
    id: list

    required property var editor
    readonly property alias hand: hand

    function take(reply) {
        const own = (reply.playlist.sources ?? []).find(source => source.kind === "hand");
        return reply.items.slice(0, own ? own.count : reply.items.length);
    }

    movable: editor.manual
    choosable: editor.manual && editor.items.length > 1
    removeText: editor.manual ? App.tr("Remove") : ""
    addText: editor.manual ? App.tr("Add wallpapers…") : ""
    otherText: editor.manual ? App.tr("Add the pictures of a folder, once…") : ""
    otherIcon: "folder-add"
    model: editor.items.map(item => ({
                "name": item.title ?? item.uid,
                "picture": item.thumb ? "file://" + item.thumb : "",
                "where": editor.shownNow.includes(item.uid) ? App.tr("on screen now") : ""
            }))
    head: PlaylistHand {
        id: hand

        visible: list.choosable
        editor: list.editor
        list: list
    }
    onPicked: indexes => chosen = indexes
    onEverything: chosen = editor.items.map((_, index) => index)
    onUnchosen: chosen = []
    onChosenRemoved: hand.removeChosen()
    onRemoved: index => hand.removeAt([index])
    onReordered: (from, to) => editor.edit("MoveItem", [from, to, editor.items[from].uid])
    onOtherAdded: folder.open()
    onAdded: applicationWindow().showPage(0, {
        "all": true,
        "choosing": true,
        "into": {
            "uid": editor.uid,
            "name": editor.playlist.name ?? ""
        }
    })

    Chooser {
        id: folder

        mode: Chooser.Folder
        onAccepted: App.act("AddFolder", [list.editor.uid, App.path(selectedFolder), false], "Playlists1", reply => applicationWindow().showPassiveNotification(App.tr("The folder has %1 pictures and videos", reply[0])))
    }
}
