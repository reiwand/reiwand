import QtQuick
import io.github.reiwand.app

QtObject {
    required property var page

    function exercise() {
        const tools = Qt.createComponent("SceneSwarmTools.qml").createObject(page, {
            "page": page,
            "system": "flakes"
        });
        const written = () => JSON.parse(page.editor.value("/scene/particles/flakes/perspective") || "null");
        tools.edit("perspective", {
            "focal": 500
        });
        tools.load();
        if (written()?.focal !== 500 || "drag" in written())
            throw new Error("depth: the perspective was not written with its focal and near only: " + JSON.stringify(written()));
        tools.edit("perspective", {
            "off": true
        });
        tools.load();
        tools.destroy();
    }
}
