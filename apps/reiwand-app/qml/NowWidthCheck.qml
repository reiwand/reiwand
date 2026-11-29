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
        block.groups.playlist = {
            "uid": "probe",
            "name": words,
            "next_at": Date.now() / 1000 + 1500
        };
        try {
            block.groups.forceLayout();
            block.tasks.forceLayout();
            block.forceLayout();
            const left = Look.margin + Look.menuWidth;
            must(block.tasks.room > 0 && block.groups.room > 0, "the lines do not know their room");
            for (const [name, item] of [["the failed job", block.tasks], ["the list", block.groups.list.list]]) {
                const x = item.mapToItem(frame, 0, 0).x;
                must(item.visible && x >= left - 1, name + " runs over the menu: starts at " + Math.round(x) + ", the menu ends at " + left);
            }
            const edge = item => item.mapToItem(frame, item.width, 0).x;
            const list = block.groups.list;
            const playback = block.playback;
            const controls = block.controls;
            must(list.y + list.height <= playback.y && playback.y + playback.height <= controls.y, "the list, the playback group and the wallpaper group do not stand in rows of their own");
            must(Math.abs(edge(list) - edge(controls)) < 1 && Math.abs(edge(playback) - edge(controls)) < 1, "the rows of the header do not end at one edge");
            must(list.list.height === playback.height && playback.height === controls.height, "the rows of the header are not as tall as each other");
        } finally {
            App.backend.jobs = before;
            block.groups.playlist = Qt.binding(() => block.none ? null : block.playlist);
        }
    }
}
