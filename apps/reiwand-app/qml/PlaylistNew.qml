import QtQuick
import io.github.reiwand.app

QtObject {
    id: creator

    required property var page
    readonly property bool opened: false
    property bool naming: false

    function free() {
        const taken = (page.playlists ?? []).map(list => list.name);
        const plain = App.tr("New list");
        if (!taken.includes(plain))
            return plain;
        for (let n = 2; ; n++) {
            const next = App.tr("New list %1", n);
            if (!taken.includes(next))
                return next;
        }
    }

    function start(from) {
        open();
    }

    function open() {
        App.act("Create", [free(), String(page.query ?? "").trim()], "Playlists1", made => {
            if (!creator)
                return;
            creator.naming = true;
            creator.page.opened = made[0];
        });
    }

    function claim() {
        const was = naming;
        naming = false;
        return was;
    }

    function close() {
    }
}
