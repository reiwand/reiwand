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
}
