import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function rotation() {
        const row = page.editor.rotating;
        must(row !== undefined && row.visible, "the rotation of a running list is not on its page");
        must((page.actions ?? []).length === 0, "the actions of the list hide behind a menu of the page");
        const words = (row.words ?? []).map(word => word.text);
        must(words.join("|") === App.tr("Stop the list"), "the rotation row does not offer Stop the list, once, in words: " + words.join("|"));
        const bar = Qt.createComponent("NowPlayback.qml").createObject(page, {
            "screen": "DP-1",
            "info": {},
            "playlist": page.playlist
        });
        const icon = bar.stopper.icon;
        bar.destroy();
        must(row.words[0].icon === icon, "the stop of the list has another icon than in the header: " + row.words[0].icon + " and " + icon);
        must(row.note === page.shelf.note(page.playlist) && row.note !== "", "the rotation row does not say when the list changes");
        const kept = page.editor.playlist;
        page.editor.playlist = Object.assign({}, kept, {
            "count": 0,
            "outputs": [],
            "sources": [{"count": 0, "kind": "hand", "value": "", "weight": 1}]
        });
        const hollow = [row.text, row.words[0].text, row.words[0].off === true, row.note];
        page.editor.playlist = kept;
        must(hollow.join("|") === [App.trc("playlists", "Rotation"), App.trc("playlists", "Start"), "true", App.tr("Add wallpapers first")].join("|"), "the rotation row is named by its state, or offers Start for an empty list without saying why it cannot: " + hollow.join("|"));
    }

    function more() {
        const view = page.editor.more;
        const kept = page.editor.playlist;
        const mixed = Object.assign({}, kept, {
            "sources": kept.sources.concat([{
                    "count": 1,
                    "kind": "library",
                    "value": "fav:yes",
                    "weight": 1
                }])
        });
        page.editor.playlist = mixed;
        view.forceActiveFocus(Qt.TabFocusReason);
        view.enter();
        const shown = [];
        const walk = item => item.visible && (item.lit !== undefined ? shown.push(item) : Array.from(item.children).forEach(walk));
        walk(view.rows);
        const top = shown.map(row => row.mapToItem(view.rows, 0, 0).y).reduce((a, b) => Math.min(a, b), Infinity);
        const lit = shown.find(row => row.activeFocus);
        const high = lit !== undefined && lit.mapToItem(view.rows, 0, 0).y === top;
        page.editor.playlist = kept;
        must(high, "opening More does not light its first shown row: " + (lit ? lit.text : "none"));
        const removal = Array.from(page.editor.rows.children).find(row => row.text === App.tr("Remove the list"));
        must(removal !== undefined && removal.kind !== "page" && (removal.words[0] ?? {}).tone === "coral", "Remove the list is not on the page of the list as coral words");
        must(page.editor.moreRow.text === App.tr("Rules and history") && page.editor.moreRow.note === "", "the second page of a list is called More and described with an index: " + page.editor.moreRow.text);
    }

    function bare() {
        const editor = page.editor;
        const kept = editor.playlist;
        editor.playlist = Object.assign({}, kept, {
            "count": 0,
            "sources": [{
                    "count": 0,
                    "kind": "hand",
                    "value": "",
                    "weight": 1
                }]
        });
        const empty = editor.empty;
        const shown = empty !== undefined && empty.visible;
        const cards = CheckKit.find(editor.rows, item => item.adder !== undefined && item.actions !== undefined && item.visible) !== null;
        const main = shown && empty.words.button.visible && empty.words.button.highlighted && empty.words.action === App.tr("Add wallpapers…");
        let opened = false;
        if (shown) {
            empty.source.clicked();
            const menu = CheckKit.find(editor.rows, item => item.adder !== undefined && item.actions !== undefined).menu;
            opened = menu.visible && menu.opener === empty.source;
            menu.close();
        }
        editor.playlist = kept;
        must(shown && !cards, "a new list with no wallpapers shows its sources instead of an empty state");
        must(main, "the empty list has no main action to add wallpapers");
        must(opened, "Add a source of the empty list does not open the menu of sources beside it");
    }

    function folders() {
        const rows = Array.from(page.editor.more.rows.children);
        const follow = rows.filter(row => row.visible && row.text === "Follow a folder…");
        must(follow.length === 0, "More still offers a third way to add a folder");
    }

    function foot() {
        const text = page.shelf.caption({
            "count": 12,
            "rules": {
                "interval": "30m"
            },
            "outputs": []
        });
        const card = Qt.createQmlObject("import QtQuick; import io.github.reiwand.app; Card { title: \"Costa\"; Item { width: 200; height: 40 } }", page);
        card.caption = text;
        const shown = CheckKit.find(card, item => item.text === text && item.truncated !== undefined);
        const cut = shown === null || shown.truncated;
        card.destroy();
        must(!cut, "the foot of a lit cover is cut before it says whether the list runs");
    }

    function emptyCover() {
        const all = page.playlists;
        page.playlists = all.concat([Object.assign({}, all[0], {
                "uid": "empty",
                "name": "Noche",
                "count": 0,
                "outputs": []
            })]);
        const entry = page.shelf.entries.find(item => item.uid === "empty");
        page.playlists = all;
        must(entry !== undefined && entry.icon !== "" && entry.note === App.tr("Empty"), "the cover of an empty list is a blank rectangle with nothing that says it is empty");
    }

    function fading() {
        let frame = page.parent;
        while (frame && frame.seat === undefined)
            frame = frame.parent;
        const fade = frame ? CheckKit.find(frame, item => item.below !== undefined && item.seat !== undefined) : null;
        must(fade !== null, "the options panel has no fade at its foot");
        const view = page.editor.more.contentItem;
        page.editor.more.enter();
        const pad = Qt.createQmlObject("import QtQuick; Item { width: 1; height: 900 }", page.editor.more.rows);
        page.editor.more.rows.forceLayout();
        view.contentY = 0;
        const room = frame.seat.height - view.mapToItem(frame.seat, 0, 0).y;
        must(view.contentHeight > room, "More fits its panel here, so its foot cannot be checked: " + view.contentHeight + " " + room);
        const top = fade.below;
        view.contentY = view.contentHeight - room;
        const end = fade.below;
        view.contentY = 0;
        pad.destroy();
        must(top && !end, "the row cut at the foot of the panel does not fade, or the fade stays at the end: " + top + " " + end);
    }

    function leaving() {
        page.level = "more";
        page.editor.more.enter();
        page.routeBack();
        page.editor.more.departed();
        must(page.level === "" && page.editor.moreRow.activeFocus, "going back from More leaves the list page without the focus on More");
    }

    function editing() {
        const editor = page.editor;
        const kept = editor.playlist;
        editor.playlist = Object.assign({}, kept, {
            "sources": kept.sources.concat([{
                    "count": 1,
                    "kind": "library",
                    "value": "fav:yes",
                    "weight": 1
                }])
        });
        const section = CheckKit.find(editor.rows, item => item.adder !== undefined && item.actions !== undefined);
        const button = section.adder;
        section.actions.ask(1, button);
        section.actions.choose(0);
        const given = section.actions.opener;
        section.library.edit(1, button);
        const attached = section.library.opener === button;
        section.library.close();
        section.actions.opener = null;
        editor.playlist = kept;
        must(given === null && attached, "Edit… of a source gives the focus back to its row instead of to the panel it opens");
    }
}
