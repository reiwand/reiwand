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
        const row = Qt.createComponent("SceneQualityRow.qml").createObject(page, {
            "uid": "pond",
            "names": ["DP-1", "DP-2"],
            "outputs": {
                "DP-2": {
                    "item": "pond"
                }
            },
            "settings": {
                "playback.quality": "auto",
                "playback.quality.DP-2": "q3"
            }
        });
        must(row !== null, "the piece SceneQualityRow.qml does not load");
        const fixed = [row.visible, row.screen, row.kind, row.words.key];
        row.outputs = {};
        const shown = row.visible;
        row.destroy();
        must(fixed.join("|") === ["true", "DP-2", "choice", "playback.quality.DP-2"].join("|"), "the quality of this scene is not chosen right there for its screen: " + fixed.join("|"));
        must(!shown, "the quality of this scene shows without a screen");
    }
}
