import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function ordering() {
        const list = page.editor.list;
        page.editor.items = [
            {
                "uid": "a",
                "title": "A"
            },
            {
                "uid": "b",
                "title": "B"
            }
        ];
        must(list.movable && list.otherText !== "" && list.addText !== "", "a manual playlist cannot be ordered or filled at level one");
        must(list.otherText === App.tr("Add the pictures of a folder, once…"), "the hand list does not say that its folder is copied once, as Folder… of Add says it follows one: " + list.otherText);
        let moved = [];
        const seen = (from, to) => moved = [from, to];
        list.reordered.connect(seen);
        list.move(0, 1);
        list.move(0, -1);
        list.reordered.disconnect(seen);
        must(moved.length === 2 && moved[0] === 0 && moved[1] === 1, "moving a wallpaper of a playlist does not ask for its new place");
    }

    function grab(list, index, rows) {
        const handle = list.rows.itemAt(index).handle;
        const at = handle.mapToItem(null, handle.width / 2, handle.height / 2);
        App.backend.pointer(0, at.x, at.y);
        for (let step = 1; step <= 8; ++step)
            App.backend.pointer(1, at.x, at.y + step * rows * Look.sublistHeight / 8);
        return at;
    }

    function dragging() {
        const editor = page.editor;
        const list = editor.list;
        page.level = "hand";
        editor.items = Array.from({
            "length": 40
        }, (_, i) => ({
                    "uid": "w" + i,
                    "title": "W" + i
                }));
        list.forceLayout();
        editor.hand.rows.forceLayout();
        const view = list.drag.scroller();
        must(view !== null && view.contentHeight > view.height, "the wallpapers of a playlist do not scroll in their view");
        view.contentY = 0;
        const moved = [];
        const seen = (from, to) => moved.push([from, to]);
        list.reordered.connect(seen);
        list.rows.itemAt(5).forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Down, Qt.ControlModifier);
        must(JSON.stringify(moved.splice(0)) === "[[5,6]]", "Ctrl+Down does not move the wallpaper with the focus one place lower");
        const at = grab(list, 1, 2);
        must(list.drag.held === 1 && Math.abs(list.drag.lift - 2 * Look.sublistHeight) < 1, "dragging the handle of a wallpaper does not lift it: " + list.drag.lift);
        App.backend.pointer(2, at.x, at.y + 2 * Look.sublistHeight);
        const dropped = JSON.stringify(moved);
        const bottom = view.mapToItem(null, view.width / 2, view.height - 2).y;
        const last = Math.floor(list.mapFromItem(null, at.x, bottom).y / Look.sublistHeight);
        const far = grab(list, 2, 1);
        App.backend.pointer(1, far.x, bottom);
        for (let tick = 0; tick < 40; ++tick)
            list.drag.scroll();
        const scrolled = view.contentY;
        App.backend.pointer(2, far.x, bottom);
        list.reordered.disconnect(seen);
        view.contentY = 0;
        page.level = "";
        must(dropped === "[[1,3]]", "dropping a dragged wallpaper two rows lower does not move it there: " + dropped);
        must(scrolled > 0 && moved.length === 2 && moved[1][0] === 2 && moved[1][1] > last, "holding a dragged wallpaper at the edge does not scroll the list to carry it further: " + [scrolled, last, JSON.stringify(moved)].join(" "));
    }

    function exercise() {
        ordering();
        dragging();
    }
}
