import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function order() {
        const every = CheckKit.find(page.editor.rows, item => item.interval !== undefined && item.order !== undefined);
        const row = every ? every.order.rows.itemAt(0) : null;
        const below = row !== null && row.row.mapToItem(page.editor.rows, 0, 0).y > every.interval.mapToItem(page.editor.rows, 0, 0).y;
        must(every !== null && every.order.count === 1 && below, "the order of a list is not on its page, under Changes every");
        must(row.row.text === App.field("order") && row.row.kind === "choice", "the order of a list is not a choice row: " + row.row.text);
    }

    function wallpapers() {
        const editor = page.editor;
        const kept = editor.playlist;
        const hand = kept.sources.find(source => source.kind === "hand") ?? {"count": 3, "kind": "hand", "value": "", "weight": 1};
        editor.playlist = Object.assign({}, kept, {
            "count": Math.max(1, hand.count),
            "sources": [Object.assign({}, hand, {"count": Math.max(1, hand.count)})]
        });
        const solo = [editor.solo, editor.list.parent === editor.spot, editor.spot.visible, editor.list.visible];
        const hidden = CheckKit.find(editor.rows, item => item.visible && item.weighable !== undefined) === null;
        const note = CheckKit.find(editor.rows, item => item.visible && String(item.text ?? "").includes(App.tr("Each source shows all its wallpapers before repeating one.")));
        editor.playlist = kept;
        must(solo.join() === "true,true,true,true", "the wallpapers of a list chosen by hand hide behind its source instead of showing on its page: " + solo.join());
        must(hidden, "a list chosen by hand still shows a source row above its wallpapers");
        must(note === null, "a list with one source still explains how a source works");
    }

    function notes() {
        const more = page.editor.more;
        const search = CheckKit.find(more.rows, item => item.kind === "field" && item.text === App.tr("Pick wallpapers by search"));
        must(search !== null && search.placeholder === App.tr("e.g. snow"), "the search of a list is empty with no example");
        const all = [];
        const walk = item => (item.note !== undefined && all.push(item), Array.from(item.children).forEach(walk));
        walk(more.rows);
        const twice = all.filter(item => item.text === App.field("advance_while_paused") && item.note !== "");
        must(twice.length === 0, "keeping on while paused has a subtitle that repeats its name");
        const times = page.editor.times;
        const loose = Array.from(times.rows.children).filter(item => item.visible && item !== times.rules);
        must(loose.length === 0, "the fixed times explain the control in a paragraph under the rows");
    }

    function menu() {
        const every = CheckKit.find(page.editor.rows, item => item.interval !== undefined && item.order !== undefined);
        const row = every.order.rows.itemAt(0).row;
        row.act();
        const box = CheckKit.find(row, item => item.picker !== undefined);
        const picker = box ? box.picker : null;
        const items = [];
        const walk = item => (item.picking !== undefined && item.visible && items.push(item), Array.from(item.children).forEach(walk));
        walk(picker.contentItem);
        const marks = item => item.lit ? 1 : 0;
        const opened = [items.length, items.map(marks).reduce((a, b) => a + b, 0), items.findIndex(item => item.lit), items.findIndex(item => item.current)];
        const ticked = items.map(item => CheckKit.find(item, child => child.name === "check-bold" && child.visible) !== null);
        const other = items.find(item => !item.current);
        other.pointed();
        const pointed = [items.map(marks).reduce((a, b) => a + b, 0), other.lit];
        picker.close();
        must(opened[0] === 2 && opened[1] === 1 && opened[2] === opened[3], "the menu of a row does not open with one highlight on the applied option: " + opened.join());
        must(ticked.filter(on => on).length === 1 && ticked[opened[3]], "the applied option of a menu has no mark of its own: " + ticked.join());
        must(pointed.join() === "1,true", "the pointer adds a second highlight to a menu instead of moving the one it has: " + pointed.join());
    }

    function exercise() {
        menu();
        order();
        wallpapers();
        notes();
    }
}
