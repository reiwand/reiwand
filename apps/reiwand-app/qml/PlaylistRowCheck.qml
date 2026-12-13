import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function rows(model) {
        return Qt.createComponent("Sublist.qml").createObject(page, {
            "width": 600,
            "choosable": true,
            "model": model.map(name => ({
                        "name": name
                    }))
        });
    }

    function button(list, index) {
        return CheckKit.find(list.rows.itemAt(index), item => item.text === App.tr("Remove"));
    }

    function showing() {
        const list = rows(["A", "B", "C"]);
        list.rows.itemAt(1).forceActiveFocus(Qt.TabFocusReason);
        const seen = [0, 1, 2].map(index => button(list, index).opacity);
        const kept = [0, 1, 2].every(index => button(list, index).visible);
        const said = list.rows.itemAt(0).Accessible.description;
        list.destroy();
        must(seen.join() === "0,1,0", "the Remove of a row shows on every row instead of the lit one: " + seen.join());
        must(kept, "a hidden Remove leaves its place, so the row jumps when it shows");
        must(said.indexOf(App.tr("Delete removes it")) >= 0, "a screen reader is not told that Delete removes the row: " + said);
    }

    function undoing() {
        const editor = page.editor;
        const list = editor.list;
        const hand = list.hand;
        const notices = applicationWindow().shell.notices;
        page.level = "hand";
        editor.items = ["a", "b", "c"].map(uid => ({
                    "uid": uid,
                    "title": uid.toUpperCase()
                }));
        hand.asked = [];
        list.removed(1);
        const asked = JSON.stringify(hand.asked);
        notices.clear();
        hand.undoable(editor.uid, [1], ["b"])();
        const told = [notices.text, notices.action, typeof notices.callback];
        notices.clear();
        page.level = "";
        must(asked === JSON.stringify([[1], ["b"]]), "the Remove of one row does not go through the removal that offers Undo: " + asked);
        must(told.join() === [App.tr("One wallpaper was removed from “%1”.", editor.playlist.name ?? ""), App.tr("Undo"), "function"].join(), "removing one wallpaper does not offer to undo it: " + told.join());
    }

    function exercise() {
        showing();
        undoing();
    }
}
