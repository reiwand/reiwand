import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function choosing() {
        const editor = page.editor;
        const list = editor.list;
        const hand = list.hand;
        editor.wallpapers.open = true;
        editor.items = ["a", "b", "c", "d", "e", "f"].map(uid => ({
                    "uid": uid,
                    "title": uid.toUpperCase()
                }));
        list.forceLayout();
        const idle = [hand.visible, hand.count, hand.y < list.rows.itemAt(0).y];
        list.rows.itemAt(1).forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Space, 0);
        App.backend.press(Qt.Key_Down, Qt.ShiftModifier);
        App.backend.press(Qt.Key_Down, Qt.ShiftModifier);
        const ranged = list.chosen.slice().sort().join("");
        list.tap(5, Qt.ControlModifier);
        const picked = hand.entries();
        const at = picked[0];
        const uids = picked[1];
        App.backend.press(Qt.Key_A, Qt.ControlModifier);
        const every = list.chosen.length;
        App.backend.press(Qt.Key_Escape, 0);
        const left = list.chosen.length;
        list.tap(0, 0);
        const plain = list.chosen.length;
        editor.wallpapers.open = false;
        must(idle.join() === "true,0,true", "the bar of the wallpapers chosen by hand is missing above them: " + idle.join());
        must(ranged === "123", "Space and Shift+Down do not choose a range of wallpapers: " + ranged);
        must(at.join() === "1,2,3,5" && uids.join("") === "bcdf", "Ctrl+click does not add a wallpaper to the chosen ones: " + at.join());
        must(every === 6 && left === 0 && plain === 0, "Ctrl+A, Esc or a plain click do not choose all, none and none: " + [every, left, plain].join());
    }

    function undoing() {
        const notices = applicationWindow().shell.notices;
        page.editor.list.hand.told(3, () => {});
        const removed = [notices.text, notices.action, typeof notices.callback];
        notices.hide();
        const sources = CheckKit.find(page.editor, item => item.most === 8 && item.dropper !== undefined);
        sources.dropper.told(["a", "b"], "uid", 1, 2, "Sea");
        const forgotten = [notices.text, notices.action];
        notices.hide();
        must(removed.join() === [App.tr("%1 wallpapers were removed from “%2”.", 3, page.editor.playlist.name ?? ""), App.tr("Undo"), "function"].join(), "removing several wallpapers does not offer to undo it: " + removed.join());
        must(forgotten.join() === [App.tr("“Chosen by hand” and its %1 wallpapers were removed from “%2”.", 2, "Sea"), App.tr("Undo")].join(), "forgetting the wallpapers chosen by hand does not offer to undo it: " + forgotten.join());
    }

    function dropping() {
        const editor = page.editor;
        const kept = editor.playlist;
        editor.playlist = Object.assign({}, kept, {
            "sources": [
                {
                    "kind": "library",
                    "value": "tag:sea",
                    "weight": 1,
                    "count": 37
                },
                {
                    "kind": "hand",
                    "value": "",
                    "weight": 2,
                    "count": 5
                }
            ]
        });
        const sources = CheckKit.find(editor, item => item.most === 8 && item.dropper !== undefined);
        const button = sources.adder;
        sources.drop(1, button);
        const asked = [sources.dropper.opened, sources.dropper.opener === button, sources.dropper.options[1].text];
        sources.dropper.close();
        editor.playlist = kept;
        must(asked.join() === ["true", "true", App.tr("Forget its %1 wallpapers", 5)].join(), "removing the source chosen by hand does not ask, beside its button, whether to forget its wallpapers: " + asked.join());
    }

    function exercise() {
        choosing();
        undoing();
        dropping();
    }
}
