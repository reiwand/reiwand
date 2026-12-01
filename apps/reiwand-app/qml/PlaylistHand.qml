import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Selection {
    id: bar

    required property var editor
    required property var list
    readonly property string name: editor.playlist.name ?? ""

    function said(count) {
        return count === 1 ? App.tr("One wallpaper was removed from “%1”.", name) : App.tr("%1 wallpapers were removed from “%2”.", count, name);
    }

    function told(count, undo) {
        applicationWindow().showPassiveNotification(said(count), "long", App.tr("Undo"), undo);
    }

    function entries() {
        const at = list.chosen.slice().sort((a, b) => a - b);
        return [at, at.map(index => editor.items[index].uid)];
    }

    property var asked: []

    function undoable(uid, at, uids) {
        return () => bar.told(at.length, () => {
            bar.list.keep = at[0];
            App.act("InsertEntries", [uid, at, uids], "Playlists1");
        });
    }

    function removeAt(at) {
        const uids = at.map(index => editor.items[index].uid);
        asked = [at, uids];
        editor.edit("RemoveEntries", [at, uids], undoable(editor.uid, at, uids));
    }

    function removeChosen() {
        removeAt(entries()[0]);
    }

    function keyed() {
        list.keep = Math.min(...list.chosen);
        removeChosen();
    }

    function removeAll() {
        const uid = editor.uid;
        editor.edit("ClearEntries", [], reply => bar.told((reply[0] ?? []).length, () => {
            bar.list.keep = 0;
            App.act("AddItems", [uid, reply[0] ?? []], "Playlists1");
        }));
    }

    x: Look.rowSide + Look.e4
    width: list.width - x - Look.rowEnd
    count: list.chosen.length
    quietWhenNone: true
    skipsArrows: true
    size: Look.tBody
    ending: count === 0

    Text {
        visible: bar.count === 0
        text: App.tr("Ctrl+click, Shift or Space chooses several")
        color: Look.mist
        font.family: Look.textFont
        font.pixelSize: Look.tFoot
    }

    QQC2.Button {
        id: remove

        visible: bar.count > 0
        icon.name: "x"
        text: App.tr("Remove")
        property bool ownsEnter: true

        Keys.onSpacePressed: event => event.accepted = true
        Keys.onReturnPressed: bar.keyed()
        Keys.onEnterPressed: bar.keyed()
        onClicked: bar.removeChosen()
    }

    QQC2.Button {
        visible: bar.count > 0 && bar.count < bar.editor.items.length
        flat: true
        text: App.tr("Choose all")
        onClicked: bar.list.everything()
    }

    QQC2.Button {
        visible: bar.count > 0
        flat: true
        text: App.tr("Stop choosing")
        onClicked: bar.list.unchosen()
    }

    end: QQC2.Button {
        id: all

        visible: bar.count === 0
        flat: true
        text: App.tr("Remove all")
        property bool ownsEnter: true

        Keys.onSpacePressed: event => event.accepted = true
        Keys.onReturnPressed: clicked()
        Keys.onEnterPressed: clicked()
        onClicked: bar.removeAll()

        contentItem: Text {
            text: all.text
            font: all.font
            color: Look.coral
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
        }
    }
}
