import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function rows(model) {
        return Qt.createComponent("Sublist.qml").createObject(page, {
            "width": 600,
            "choosable": true,
            "model": model.map(name => ({
                        "name": name
                    }))
        });
    }

    function button(list, index) {
        return CheckKit.find(list.rows.itemAt(index), item => item.text === App.tr("Remove"));
    }

    function showing() {
        const list = rows(["A", "B", "C"]);
        list.rows.itemAt(1).forceActiveFocus(Qt.TabFocusReason);
        const seen = [0, 1, 2].map(index => button(list, index).opacity);
        const kept = [0, 1, 2].every(index => button(list, index).visible);
        const said = list.rows.itemAt(0).Accessible.description;
        list.destroy();
        must(seen.join() === "0,1,0", "the Remove of a row shows on every row instead of the lit one: " + seen.join());
        must(kept, "a hidden Remove leaves its place, so the row jumps when it shows");
        must(said.indexOf(App.tr("Delete removes it")) >= 0, "a screen reader is not told that Delete removes the row: " + said);
    }

    function exercise() {
        showing();
    }
}
