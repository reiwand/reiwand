import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QtObject {
    id: check

    required property var page
    readonly property var library: page.library
    readonly property var covers: page.covers

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function exercise() {
        wheel();
        typing();
        returning();
        filters();
        order();
        refill();
        emptied();
    }

    function emptied() {
        const bar = page.bar;
        const found = Qt.createQmlObject("import QtQuick; QtObject { property int total: 3; property bool loading: false; property string error: \"\" }", page);
        const state = Qt.createComponent("LibraryState.qml").createObject(page, {
            "page": {
                "library": found,
                "band": Qt.rect(0, 0, 0, 0),
                "upper": Qt.rect(0, 0, 0, 0)
            },
            "bar": bar
        });
        bar.find.begin(Qt.TabFocusReason);
        bar.find.text = "zzq";
        const before = bar.Window.activeFocusItem;
        found.total = 0;
        App.backend.press(Qt.Key_Backspace, 0);
        const kept = [bar.find.text, bar.find.activeFocus, bar.Window.activeFocusItem === before];
        state.destroy();
        found.destroy();
        bar.clear();
        covers.view.view.forceActiveFocus(Qt.TabFocusReason);
        must(kept.join() === "zz,true,true", "a search with no match takes the focus away from the search box: " + kept.join());
    }

    function filters() {
        const bar = page.bar;
        const kept = bar.word;
        bar.word = 5;
        const found = [bar.term, bar.shown.includes(5), App.libraryFilter.word, bar.find.placeholder === App.tr("Search in %1", App.tr("From sources"))];
        bar.word = kept;
        must(found.join() === "provider:yes,true,5,true", "the source filter is not a word of the bar, or the bar forgets it: " + found.join());
        chips();
    }

    function chips() {
        const bar = page.bar;
        const model = bar.model;
        const set = text => model.split(text).sort().join(" ");
        bar.clear();
        model.toggle("tag:\"blue sky\"");
        model.toggle("orient:portrait");
        model.toggle("orient:landscape");
        const picked = [set(bar.chips), bar.filters.text === App.tr("Filters · %1", 2), App.libraryFilter.chips === bar.chips, bar.filtered];
        must(picked.join() === "orient:landscape tag:\"blue sky\",true,true,true", "the chips do not make one search, or two orientations stay: " + picked.join());
        bar.word = 1;
        model.toggle("kind:package");
        const kinded = [bar.word, bar.term, set(bar.chips)];
        bar.words.picked(bar.shown.indexOf(0));
        kinded.push(set(bar.chips));
        must(kinded.join("|") === "0||kind:package orient:landscape tag:\"blue sky\"|orient:landscape tag:\"blue sky\"", "a kind chip and a tab both decide the kind: " + kinded.join("|"));
        model.drop("tag:\"blue sky\"");
        const dropped = bar.chips;
        bar.clear();
        must(dropped === "orient:landscape" && bar.chips === "" && !bar.filtered, "a chip is not removed by its ✕ or the bar does not clear: " + dropped);
    }

    function order() {
        const order = page.order;
        const found = [order.unique(["a", "", "a", "b"]).join("+"), order.mark("x")];
        must(found.join() === "a+b,", "what is in use does not lead the grid once: " + found.join());
    }

    function wheel() {
        const shelf = covers.shelf;
        shelf.currentIndex = 0;
        shelf.turn(0, -120);
        shelf.turn(0, -60);
        const one = shelf.currentIndex;
        shelf.turn(0, -60);
        page.bar.turned(0, 120);
        shelf.turn(0, 120 * library.total);
        must([one, shelf.currentIndex, shelf.turning].join() === "1,0,true", "the wheel does not move the shelf one wallpaper per notch: " + [one, shelf.currentIndex].join());
        const cover = shelf.view.currentItem;
        const at = cover.mapToItem(null, cover.width / 2, cover.height / 2);
        App.backend.wheel(at.x, at.y, -120);
        must(shelf.currentIndex === 1, "a real turn of the wheel over the shelf does not reach it: " + shelf.currentIndex + " under " + under(cover.Window.contentItem, at.x, at.y));
        shelf.currentIndex = 0;
    }

    function under(item, x, y) {
        const chain = [];
        for (let here = item, p = Qt.point(x, y); here; ) {
            chain.push(String(here).split("(")[0]);
            const next = here.childAt(p.x, p.y);
            if (next)
                p = here.mapToItem(next, p.x, p.y);
            here = next;
        }
        return chain.join(" > ");
    }

    function refill() {
        const shelf = covers.shelf;
        shelf.currentIndex = 2;
        shelf.view.forceActiveFocus(Qt.TabFocusReason);
        covers.visible = false;
        shelf.currentIndex = -1;
        covers.visible = Qt.binding(() => library.total > 0);
        const found = [shelf.currentIndex, shelf.view.activeFocus];
        App.backend.press(Qt.Key_Right, 0);
        found.push(shelf.currentIndex);
        shelf.currentIndex = 0;
        must(found.join() === "0,true,1", "the shelf has no lit wallpaper or does not move after its result goes empty and comes back: " + found.join());
    }

    function typing() {
        const bar = page.bar;
        bar.find.begin(Qt.TabFocusReason);
        bar.find.text = "a";
        library.reloaded();
        covers.keep();
        const kept = bar.find.activeFocus;
        bar.clear();
        covers.view.view.forceActiveFocus(Qt.TabFocusReason);
        must(kept, "a reply of the search takes the focus away from the search box");
    }

    function returning() {
        const bar = page.bar;
        const erased = enter => {
            bar.find.text = "sea";
            bar.filters.forceActiveFocus(Qt.TabFocusReason);
            enter();
            App.backend.press(Qt.Key_Backspace, 0);
            return bar.find.text;
        };
        const found = [erased(() => bar.seek("")), erased(() => bar.seek("s")), erased(() => App.backend.press(Qt.Key_Backtab, Qt.ShiftModifier))];
        bar.clear();
        covers.view.view.forceActiveFocus(Qt.TabFocusReason);
        must(found.join() === "se,sea,se", "after the filters button has the focus, Ctrl+F, a letter or Shift+Tab does not go back to the text of the search box: " + found.join());
    }

    function shelf() {
        Qt.createComponent("CoverShelfCheck.qml").createObject(check, {
            "page": page
        }).exercise();
    }

    function card() {
        Qt.createComponent("LibraryCardCheck.qml").createObject(check, {
            "page": page
        }).exercise();
    }

    function scrolling() {
        const bar = page.covers.grid.view.QQC2.ScrollBar.vertical;
        must(bar !== null && bar.policy === QQC2.ScrollBar.AlwaysOn && bar.interactive, "the full grid of the library has no scroll bar to drag");
    }
}
