import QtQuick

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function exercise() {
        const asks = Qt.createComponent("NowAsk.qml").createObject(page);
        must(asks !== null, "the permission line does not load");
        const showing = (scene, key, more) => ({
                    "shown": Object.assign({
                        "DP-1": {
                            "scene": scene,
                            "key": key ?? "",
                            "title": scene,
                            "undecided": scene === "plain" ? [] : ["pointer"]
                        }
                    }, more ?? {})
                });
        const line = () => asks.lines.count > 0 ? asks.lines.itemAt(0) : null;
        asks.inputs = showing("pond");
        must(asks.all.length === 1 && line()?.scene === "pond", "the question of the wallpaper on the screen is not in the header");
        asks.inputs = showing("plain");
        must(asks.all.length === 0 && asks.lines.count === 0, "the question of a wallpaper no longer shown stays after it was changed to one that asks nothing");
        asks.inputs = showing("sea");
        must(line()?.scene === "sea", "the question does not follow the wallpaper now shown");
        asks.inputs = showing("pond", "sha256:bb");
        must(line()?.key === "sha256:bb", "the question of another package with the same id stays on the one no longer shown");
        asks.inputs = showing("pond", "", {
            "HDMI-1": {
                "scene": "sea",
                "title": "sea",
                "undecided": ["audio", "audio_network"]
            },
            "DP-2": {
                "scene": "pond",
                "title": "pond",
                "undecided": ["pointer"]
            }
        });
        must(asks.lines.count === 2 && asks.lines.itemAt(1).network, "two screens do not get one line each, or the network is not said: " + asks.lines.count);
        const one = asks.lines.itemAt(0);
        const box = item => item.mapToItem(asks, 0, 0);
        const right = item => box(item).x + item.width;
        asks.room = 2000;
        must(one.wide && right(one.words) <= box(one.buttons).x && Math.abs(right(one.buttons) - right(one)) < 1, "on a wide window the words and the buttons overlap or are not aligned right");
        must(Math.abs((box(one.words).y + one.words.height / 2) - (box(one.buttons).y + one.buttons.height / 2)) < 1, "the words are not on the axis of the buttons");
        asks.room = 200;
        must(!one.wide && box(one.buttons).y >= box(one.words).y + one.words.height && Math.abs(right(one.buttons) - right(one.words)) < 1, "on a narrow window the buttons do not go under the words, aligned right");
        asks.destroy();
    }
}
