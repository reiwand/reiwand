import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page
    property PlaylistSourceRowsCheck shapes: PlaylistSourceRowsCheck {
        page: check.page
    }

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function all(item, test) {
        const found = [];
        const walk = here => {
            if (test(here))
                found.push(here);
            (here.children ?? []).forEach(walk);
        };
        walk(item);
        return found;
    }

    function exercise() {
        const editor = page.editor;
        const sources = CheckKit.find(editor, item => item.most === 8 && item.adder !== undefined);
        must(sources !== null && sources.list.length === (editor.playlist.sources ?? []).length, "the playlist page does not list its sources");
        const kept = editor.playlist;
        editor.playlist = Object.assign({}, kept, {
            "sources": [
                {
                    "kind": "provider",
                    "value": "unsplash",
                    "weight": 3,
                    "count": 240
                },
                {
                    "kind": "library",
                    "value": "tag:sea",
                    "weight": 1,
                    "count": 37
                },
                {
                    "kind": "folder",
                    "value": "/pictures/Trip",
                    "weight": 2,
                    "count": 0
                }
            ]
        });
        const found = [sources.share(sources.list[0]), sources.share(sources.list[1]), sources.share(sources.list[2]), sources.name(sources.list[2]), editor.manual];
        const rows = all(editor, item => item.idle !== undefined && item.source !== undefined);
        const idle = rows.filter(row => row.idle);
        sources.menu.open();
        const menu = [sources.menu.opener === sources.adder, sources.menu.options[3].off === true];
        const hand = sources.menu.options[3];
        sources.menu.providers = [];
        const gone = sources.menu.options[0];
        sources.menu.providers = ["wallhaven"];
        const enabled = sources.menu.options[0];
        const shown = text => CheckKit.find(sources.menu, item => item.text === text && item.note !== undefined)?.note;
        sources.menu.close();
        must(gone.off === true && gone.reason === App.tr("Set up a provider in Sources first"), "a disabled provider option does not say why: " + gone.reason);
        must(enabled.off !== true && enabled.note === App.tr("at random"), "an enabled provider option lost its note: " + enabled.note);
        must(hand.off !== true || hand.reason === App.tr("This list already has one"), "the hand option does not say why it is disabled: " + hand.reason);
        must(shown(App.tr("Chosen by hand")) === (hand.off === true ? hand.reason : hand.note), "a disabled option shows its note instead of its reason: " + shown(App.tr("Chosen by hand")));
        sources.library.add();
        sources.library.chips.toggle("tag:sea");
        sources.library.chips.toggle("kind:scene");
        const picked = sources.library.query.split(" ").sort().join(" ");
        sources.library.close();
        editor.playlist = kept;
        must(found.join() === "75,25,0,Trip,false", "the weights do not share the changes among the sources that have wallpapers: " + found.join());
        must(rows.length === 3 && idle.length === 1, "a source with nothing to show does not say so: " + rows.length + " " + idle.length);
        must(menu.join() === "true,false", "the Add menu is not attached to its button or offers a second hand source: " + menu.join());
        must(picked === "kind:scene tag:sea", "the chips of a library source do not make its search: " + picked);
        shapes.exercise();
    }
}
