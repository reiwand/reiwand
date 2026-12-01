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

    function arrows() {
        const editor = page.editor;
        const list = editor.list;
        const hand = list.hand;
        editor.wallpapers.open = true;
        editor.items = ["a", "b", "c"].map(uid => ({
                    "uid": uid,
                    "title": uid.toUpperCase()
                }));
        list.forceLayout();
        const all = CheckKit.find(hand, item => item.text === App.tr("Remove all"));
        let clicks = 0;
        const count = () => clicks++;
        all.clicked.connect(count);
        editor.wallpapers.forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Down, 0);
        const down = list.rows.itemAt(0).activeFocus;
        App.backend.press(Qt.Key_Up, 0);
        const up = editor.wallpapers.activeFocus;
        all.forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Space, 0);
        const spaced = clicks;
        App.backend.press(Qt.Key_Down, 0);
        const left = list.rows.itemAt(0).activeFocus;
        all.clicked.disconnect(count);
        editor.wallpapers.open = false;
        must(down, "Down from the wallpapers chosen by hand stops on a button of their bar instead of the first wallpaper");
        must(up, "Up from the first wallpaper chosen by hand stops on a button of their bar");
        must(spaced === 0, "Space on Remove all removes every wallpaper of the list");
        must(left, "Down from Remove all does not go on to the first wallpaper");
    }

    function removing() {
        const editor = page.editor;
        const list = editor.list;
        const hand = list.hand;
        editor.wallpapers.open = true;
        editor.items = ["a", "b", "c"].map(uid => ({
                    "uid": uid,
                    "title": uid.toUpperCase()
                }));
        list.forceLayout();
        const all = CheckKit.find(hand, item => item.text === App.tr("Remove all"));
        const hint = CheckKit.find(hand, item => item.text === App.tr("Ctrl+click, Shift or Space chooses several"));
        const apart = [all.parent !== hint.parent, all.parent.parent === hand, hand.ending];
        const look = [Qt.colorEqual(all.contentItem.color, Look.coral), all.icon.name === ""];
        list.tap(0, Qt.ControlModifier);
        list.unchosen();
        const back = hand.ending && all.visible;
        editor.wallpapers.open = false;
        const rows = Qt.createComponent("Sublist.qml").createObject(page, {
            "width": 600,
            "choosable": true,
            "chosen": [1, 2],
            "model": [{"name": "A"}, {"name": "B"}, {"name": "C"}]
        });
        const heard = [];
        rows.removed.connect(index => heard.push("row " + index));
        rows.chosenRemoved.connect(() => heard.push("chosen"));
        CheckKit.find(rows.rows.itemAt(1), item => item.text === App.tr("Remove")).clicked();
        rows.destroy();
        must(apart.join() === "true,true,true", "Remove all does not sit apart at the end of the line, away from the hint: " + apart.join());
        must(look.join() === "true,true", "Remove all is not quiet coral words: " + look.join());
        must(back, "Remove all does not come back after choosing and letting go");
        must(heard.join() === "row 1", "the Remove of a chosen row removes " + heard.join() + " instead of its row");
    }

    function lasting() {
        const notices = applicationWindow().shell.notices;
        notices.clear();
        let undone = 0;
        notices.show("removed", "long", App.tr("Undo"), () => undone++);
        const lasted = notices.clock.interval;
        notices.show("later", 0);
        const kept = [notices.text, notices.action];
        notices.hide();
        const next = notices.text;
        notices.clear();
        must(lasted >= 30000, "a long notice with Undo goes away after " + lasted + " ms");
        must(kept.join() === "removed," + App.tr("Undo"), "a later notice throws away the pending Undo: " + kept.join());
        must(next === "later", "the notice that came while an Undo was pending is lost: " + next);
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
        arrows();
        removing();
        lasting();
        undoing();
        dropping();
    }
}
