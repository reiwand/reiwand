import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function entering() {
        const level = page.level;
        page.level = "hand";
        const all = CheckKit.find(page.editor.list.hand, item => item.text === App.tr("Remove all"));
        const probe = Qt.createQmlObject("import QtQuick; import QtQuick.Controls; Button { property bool ownsEnter: true; property int entered: 0; property int clicks: 0; text: 'probe'; Keys.onSpacePressed: event => event.accepted = true; Keys.onReturnPressed: entered++; onClicked: clicks++ }", page);
        probe.forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Return, 0);
        App.backend.press(Qt.Key_Space, 0);
        const seen = [probe.entered, probe.clicks];
        probe.destroy();
        page.level = level;
        must(all.ownsEnter === true, "Remove all leaves Enter to the window, which turns it into the Space it ignores");
        must(seen.join() === "1,0", "a button that owns Enter does not get it, or Space still clicks it: " + seen.join());
    }

    function everything() {
        const editor = page.editor;
        const stale = editor.playlist;
        editor.playlist = Object.assign({}, stale, {
            "sources": [{
                    "kind": "hand",
                    "value": "",
                    "weight": 1,
                    "count": 3
                }]
        });
        const taken = editor.list.take({
            "playlist": {
                "uid": editor.uid,
                "sources": [{
                        "kind": "hand",
                        "value": "",
                        "weight": 1,
                        "count": 4
                    }]
            },
            "items": ["a", "b", "c", "d"].map(uid => ({
                        "uid": uid
                    }))
        });
        editor.playlist = stale;
        must(taken.length === 4, "the wallpapers chosen by hand are cut by the count the page had before, so Ctrl+A misses the last: " + taken.length);
    }

    function returning() {
        const first = page.opened;
        const level = page.level;
        const second = page.shown[1].uid;
        page.level = "";
        page.opened = second;
        page.routeBack();
        const lit = page.shelf.covers.currentIndex;
        page.opened = first;
        page.level = level;
        must(lit === 1, "back on the shelf, the lit cover is not the list just left: " + lit);
    }

    function emptied() {
        const editor = page.editor;
        const level = page.level;
        const kept = editor.playlist;
        page.level = "hand";
        editor.playlist = Object.assign({}, kept, {
            "sources": [{
                    "kind": "hand",
                    "value": "",
                    "weight": 1,
                    "count": 0
                }]
        });
        const hand = editor.hand;
        const said = [hand.nothing.visible, hand.nothing.title, hand.heading.note];
        editor.playlist = kept;
        page.level = level;
        must(said.join() === ["true", App.tr("Nothing chosen by hand yet"), App.tr("Empty")].join(), "the empty level of the wallpapers chosen by hand has no sentence of its own: " + said.join());
    }

    function exercise() {
        entering();
        everything();
        returning();
        emptied();
    }
}
