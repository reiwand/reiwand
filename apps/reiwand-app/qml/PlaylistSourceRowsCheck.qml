import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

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

    function mixed(editor) {
        editor.playlist = Object.assign({}, editor.playlist, {
            "sources": [
                {
                    "kind": "hand",
                    "value": "",
                    "weight": 3,
                    "count": 24
                },
                {
                    "kind": "library",
                    "value": "kind:scene tag:sea tag:winter rating:>=4 orient:landscape",
                    "weight": 2,
                    "count": 9
                },
                {
                    "kind": "folder",
                    "value": "/media/Photos/Holidays/2026/Mountains in the snow",
                    "weight": 1,
                    "count": 40
                },
                {
                    "kind": "library",
                    "value": "tag:winter",
                    "weight": 1,
                    "count": 0
                }
            ]
        });
        editor.rows.forceLayout();
        return all(editor, item => item.weighed !== undefined && item.source !== undefined);
    }

    function shaping() {
        const editor = page.editor;
        const kept = editor.playlist;
        const rows = mixed(editor);
        const texts = rows.map(row => all(row, item => item.text !== undefined && item.truncated !== undefined));
        const cut = texts.map((list, at) => list.filter(text => text.text === rows[at].weighed && text.truncated).length);
        const path = (texts[2] ?? []).some(text => text.text.includes("/"));
        const ends = rows.map(row => Math.round(row.more.mapToItem(editor, 0, 0).x));
        const bordered = rows.filter(row => [row].concat(Array.from(row.children)).some(item => item.radius !== undefined && (item.radius !== Look.radius || item.border.width > 0)));
        const bare = rows.map(row => all(row, item => item.icon !== undefined && item.text === "" && item.clicked !== undefined && item.visible).length);
        const said = rows.map(row => row.weighed).join("|");
        editor.playlist = kept;
        must(rows.length === 4 && cut.every(n => n === 0), "the weight and share of a source are cut: " + cut.join());
        must(said === [App.tr("Weight %1 · %2 %", 3, 50), App.tr("Weight %1 · %2 %", 2, 33), App.tr("Weight %1 · %2 %", 1, 17), App.tr("Weight %1 · %2 %", 1, 0)].join("|"), "a source does not say its weight and its share of the changes: " + said);
        must(!path, "a folder source shows its whole path in the list");
        must(ends.every(x => x === ends[0]), "the controls of the sources are not in one column: " + ends.join());
        must(bordered.length === 0, "a source is drawn as a bordered panel instead of a row");
        must(bare.every(n => n === 0), "a source has a button with an icon and no word: " + bare.join());
    }

    function exercise() {
        shaping();
    }
}
