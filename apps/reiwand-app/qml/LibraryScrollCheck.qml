import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page
    readonly property var covers: page.covers

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function exercise() {
        wheel();
        const band = Qt.rect(page.band.x, page.band.y, page.band.width, page.band.height);
        const at = () => covers.Window.activeFocusItem;
        const seen = item => {
            const y = item.mapToItem(page.scroll, 0, 0).y;
            return y >= 0 && y + item.height <= page.scroll.height;
        };
        page.all = false;
        page.band = Qt.rect(band.x, page.height - 200, band.width, 200);
        covers.shelf.currentIndex = 0;
        covers.Window.contentItem.forceActiveFocus();
        covers.keep();
        App.backend.press(Qt.Key_Tab, 0);
        const over = page.scroll.over;
        const shown = covers.keys.cardHas(at()) && seen(at());
        const where = [over, page.scroll.height, page.scroll.deep, at().mapToItem(page.scroll, 0, 0).y, at().height];
        App.backend.press(Qt.Key_Backtab, Qt.ShiftModifier);
        const back = covers.keys.viewHas(at()) ? at().mapToItem(page.scroll, 0, 0).y : -1;
        page.band = band;
        must(over && shown, "on a short band the buttons of the lit cover are out of sight when they take the focus: " + where);
        must(back >= 0, "the covers stay out of sight when they take the focus again: " + back);
    }

    function wheel() {
        const band = Qt.rect(page.band.x, page.band.y, page.band.width, page.band.height);
        page.band = Qt.rect(band.x, page.height - 200, band.width, 200);
        page.scroll.contentY = 0;
        covers.shelf.currentIndex = 0;
        const cover = covers.shelf.view.currentItem;
        const at = cover.mapToItem(null, cover.width / 2, cover.height / 4);
        App.backend.wheel(at.x, at.y, -120);
        const down = [page.scroll.contentY > 0, covers.shelf.currentIndex];
        page.bar.turned(0, 120);
        const up = [page.scroll.contentY, covers.shelf.currentIndex];
        page.band = band;
        must(down.join() === "true,0", "the wheel turns the shelf instead of scrolling a library that has more below: " + down.join());
        must(up.join() === "0,0", "the wheel over the bar does not scroll the library back up first: " + up.join());
    }
}
