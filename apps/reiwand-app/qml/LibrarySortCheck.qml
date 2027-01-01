import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page
    readonly property var bar: page.bar
    readonly property var sort: bar.sort

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function exercise() {
        const kept = [page.all, App.librarySort];
        bar.clear();
        try {
            page.all = true;
            App.librarySort = "";
            queries();
            random();
            filters();
            typed();
            start();
            keys();
        } finally {
            bar.clear();
            App.librarySort = kept[1];
            page.all = kept[0];
            page.search();
        }
    }

    function queries() {
        const today = "first:a,b   ";
        must(bar.asked(true, "first:a,b") === today && bar.asked(true, "") === "   " && sort.text === App.tr("Newest first"), "the default order does not ask what it always asked: " + bar.asked(true, "first:a,b"));
        const wanted = ["", "sort:added", "sort:title", "sort:title-", "sort:rating-", "sort:used-"];
        const wrong = wanted.filter((term, index) => {
            sort.pick(index);
            const marked = sort.menu.options.filter(option => option.current).map(option => option.text).join();
            return bar.asked(true, "first:a,b") !== (index === 0 ? today : term + "   ") || marked !== sort.orders[index].text || sort.text !== marked;
        });
        must(wrong.length === 0 && sort.orders.length === wanted.length + 1, "an order of the library does not ask its own query alone, or is not the one marked: " + wrong.join());
        const shelf = bar.asked(false, "first:a,b");
        must(shelf === "   " && !bar.filtered, "the order of the full view reaches the shelf or counts as a filter: " + shelf);
    }

    function random() {
        const seeded = () => bar.asked(true, "first:a").trim();
        sort.pick(6);
        const one = seeded();
        bar.changed();
        const same = seeded() === one;
        sort.pick(6);
        must(/^sort:random:[1-9][0-9]*$/.test(one) && same && seeded() !== one && sort.order === 6, "a random order does not keep its seed, or does not shuffle again when chosen again: " + [one, seeded()].join());
    }

    function filters() {
        sort.pick(2);
        bar.setChips("orient:landscape");
        bar.word = 6;
        const found = [bar.asked(true, "first:a"), bar.model.terms.length];
        bar.clear();
        found.push(App.librarySort, bar.filtered);
        must(found.join("|") === "sort:title fav:yes orient:landscape |1|sort:title|false", "the order and the filters do not make one search, or clearing the filters loses the order: " + found.join("|"));
    }

    function typed() {
        bar.find.text = "sea SORT:rating-";
        const found = [bar.asked(true, "first:a"), sort.text, sort.menu.options.some(option => option.current), sort.menu.text !== ""];
        bar.find.text = "";
        must(found.join("|") === "   sea SORT:rating-|SORT:rating-|false|true" && sort.text === App.tr("Name A to Z"), "an order typed in the search does not win over the button: " + found.join("|"));
    }

    function start() {
        const grid = page.covers.grid;
        page.toggle(1);
        const chosen = page.chosen.length;
        grid.currentIndex = page.library.total - 1;
        page.order.begin();
        page.order.reloaded();
        const found = [grid.currentIndex, grid.view.atYBeginning, page.chosen.length === chosen, page.order.start];
        page.stop();
        must(found.join() === "0,true,true,false", "a new order does not go to the start of the view or loses the choice: " + found.join());
    }

    function keys() {
        const at = () => sort.Window.activeFocusItem;
        sort.pick(0);
        bar.find.forceActiveFocus(Qt.TabFocusReason);
        const passed = [];
        for (let tabs = 0; tabs < 2 && !sort.activeFocus; tabs++) {
            App.backend.press(Qt.Key_Tab, 0);
            passed.push(at().Accessible.name || at().text);
        }
        must(sort.activeFocus, "Tab does not go from the search and its filters to the order: " + passed.join());
        sort.settling = false;
        App.backend.press(Qt.Key_Return, 0);
        const opened = [sort.menu.opened, sort.menu.current];
        App.backend.press(Qt.Key_Down, 0);
        App.backend.press(Qt.Key_Escape, 0);
        opened.push(App.librarySort, page.all);
        sort.menu.open();
        App.backend.press(Qt.Key_Down, 0);
        App.backend.press(Qt.Key_Return, 0);
        opened.push(App.librarySort);
        must(opened.join("|") === "true|0||true|sort:added", "the menu of the order does not follow the arrows, Enter and Esc: " + opened.join("|"));
    }
}
