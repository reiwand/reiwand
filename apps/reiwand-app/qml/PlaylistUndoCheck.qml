import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function exercise() {
        const shell = applicationWindow().shell;
        const notices = shell.notices;
        const editor = page.editor;
        const list = editor.list;
        const level = page.level;
        page.level = "hand";
        const make = uids => uids.map(uid => ({
                    "uid": uid,
                    "title": uid.toUpperCase()
                }));
        editor.items = make(["a", "b", "c", "d"]);
        list.forceLayout();
        notices.clear();
        list.hand.undoable(editor.uid, [1, 2], ["b", "c"])();
        const offered = [notices.undoKey.enabled, shell.keyHints.some(hint => hint.keys.join() === "Ctrl+Z" && hint.text === App.tr("Undo"))];
        let at = list.rows.itemAt(0);
        let steps = 0;
        while (at && at.text !== App.tr("Undo") && steps < 200) {
            at = at.nextItemInFocusChain(true);
            steps++;
        }
        list.rows.itemAt(0).forceActiveFocus(Qt.TabFocusReason);
        const tabbing = [notices.tabKey.enabled];
        notices.tabKey.activated();
        tabbing.push(notices.passive.actionButton.activeFocus, notices.tabKey.enabled);
        App.backend.press(Qt.Key_Tab, 0);
        tabbing.push(list.rows.itemAt(0).nextItemInFocusChain(true).activeFocus);
        list.rows.itemAt(3).focus = false;
        editor.items = make(["a", "d"]);
        notices.undoKey.activated();
        editor.items = make(["a", "b", "c", "d"]);
        list.forceLayout();
        list.refocus();
        editor.items = make(["a", "b", "c", "d"]).slice();
        list.forceLayout();
        list.settle();
        const back = [notices.text === "", list.rows.itemAt(1).activeFocus, notices.undoKey.enabled, shell.keyHints.some(hint => hint.keys.join() === "Ctrl+Z")];
        notices.clear();
        page.level = level;
        must(offered.join() === "true,true", "a notice with Undo has no Ctrl+Z, or the keys at the foot do not say it: " + offered.join());
        must(at && at.text === App.tr("Undo"), "Tab never reaches the Undo of the notice");
        must(tabbing.join() === "true,true,false,true", "Tab does not go to the Undo of the notice first, once, and then on from where it was: " + tabbing.join());
        must(back.join() === "true,true,false,false", "Ctrl+Z does not undo and give the focus back to the restored wallpaper: " + back.join());
    }
}
