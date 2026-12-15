import QtQuick
import io.github.reiwand.app

ListRow {
    id: rotation

    required property var editor

    function stop() {
        const was = editor.playlist;
        (was.outputs ?? []).forEach(output => App.act("Stop", [output], "Playlists1"));
        applicationWindow().showPassiveNotification(App.tr("The rotation of “%1” stopped.", was.name), "long", App.tr("Undo"), () => was.outputs.forEach(output => App.act("Start", [was.uid, output], "Playlists1")));
    }

    text: App.trc("playlists", "Rotation")
    note: editor.running ? editor.page.shelf.note(editor.playlist) : editor.hollow ? App.tr("Add wallpapers first") : ""
    words: [editor.running ? {
            "text": App.tr("Stop the list"),
            "icon": "stop-fill"
        } : {
            "text": App.trc("playlists", "Start"),
            "icon": "play-fill",
            "off": editor.hollow,
            "reason": App.tr("Add wallpapers first")
        }]
    onWorded: editor.running ? stop() : editor.page.start(editor.playlist)
}
