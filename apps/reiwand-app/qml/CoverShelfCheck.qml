import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function exercise() {
        const model = Qt.createQmlObject("import QtQuick; ListModel {}", page);
        for (const name of ["Pond", "Orbits", "Kabe", "Dusk", "Cover", "Lights", "Camp"])
            model.append({
                "uid": name,
                "title": name,
                "kind": "image"
            });
        const shelf = Qt.createComponent("CoverShelf.qml").createObject(page, {
            "width": 1200,
            "nameRole": "title",
            "model": model
        });
        shelf.currentIndex = 1;
        shelf.view.forceLayout();
        model.remove(2);
        model.remove(0);
        shelf.view.forceLayout();
        const shown = Array.from(shelf.view.contentItem.children).filter(item => item.visible && item.name !== undefined);
        const ghosts = shown.filter(item => item.index < 0).map(item => item.name);
        const stale = shown.filter(item => ["Pond", "Kabe"].includes(item.name)).map(item => item.name);
        shelf.destroy();
        model.destroy();
        must(ghosts.length === 0, "a cover removed with others stays drawn on the shelf, over the one that took its place: " + ghosts.join());
        must(stale.length === 0, "the shelf still shows covers removed with others: " + stale.join());
    }
}
