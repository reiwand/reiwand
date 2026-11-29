import QtQuick
import io.github.reiwand.app

// The lines of the now block wrap inside the content column: a failed job with a long reason, or a list
// with a long name, never runs over the menu on the left.
QtObject {
    id: check

    required property Item frame

    function must(ok, text) {
        if (!ok)
            throw new Error("now block width: " + text);
    }

    function exercise() {
        const block = frame.nowBlock;
        const before = App.backend.jobs;
        const words = "the server answered with a reason that goes on and on, about a certificate that expired and no newer one offered, then a second clause, and a third one that is longer still";
        App.backend.jobs = JSON.stringify([{
                "id": 900,
                "kind": "provider_sync",
                "target": "probe",
                "state": "failed",
                "error": {
                    "message": words
                }
            }]);
        block.rotating.playlist = {
            "uid": "probe",
            "name": words,
            "next_at": Date.now() / 1000 + 1500
        };
        try {
            block.rotating.forceLayout();
            block.tasks.forceLayout();
            block.forceLayout();
            const left = Look.margin + Look.menuWidth;
            must(block.tasks.room > 0 && block.rotating.room > 0, "the lines do not know their room");
            for (const [name, item] of [["the failed job", block.tasks], ["the list", block.rotating.list]]) {
                const x = item.mapToItem(frame, 0, 0).x;
                must(item.visible && x >= left - 1, name + " runs over the menu: starts at " + Math.round(x) + ", the menu ends at " + left);
            }
        } finally {
            App.backend.jobs = before;
            block.rotating.playlist = Qt.binding(() => block.none ? null : block.playlist);
        }
    }
}
