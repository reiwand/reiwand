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
        if (written()?.drag !== "plane")
            throw new Error("depth drag: new perspective is not written with plane: " + JSON.stringify(written()));
        const box = CheckKit.find(tools, item => item.objectName === "depth_drag");
        if (!box || !box.visible || box.checked)
            throw new Error("depth drag: the panel has no unchecked box for it");
        box.toggle();
        box.toggled();
        tools.load();
        if (written()?.drag !== "all" || !box.checked)
            throw new Error("depth drag: the box did not write all: " + JSON.stringify(written()));
        tools.edit("perspective", {
            "off": true
        });
        tools.load();
        tools.destroy();
    }
}
