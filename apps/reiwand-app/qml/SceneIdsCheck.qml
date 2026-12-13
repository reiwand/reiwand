import QtQuick
import io.github.reiwand.app

QtObject {
    required property var page

    function read(pointer) {
        return JSON.parse(page.editor.value(pointer) || "null");
    }

    function layer(id) {
        return (page.view.layers ?? []).find(l => l.id === id) ?? null;
    }

    function exercise() {
        const steps = page.view.history.done.length;
        page.run("add_layer", {
            "kind": "solid",
            "id": "ids_lead"
        });
        page.run("add_layer", {
            "kind": "solid",
            "id": "ids_kid"
        });
        page.run("layer", {
            "parent": {
                "layer": "ids_kid",
                "parent": "ids_lead"
            }
        });
        const naming = Qt.createComponent("SceneRename.qml").createObject(page, {
            "page": page
        });
        naming.ask("layer", "ids_lead");
        const pasted = naming.cleaned("Ñandú Tree-2 😀مرحبا" + "x".repeat(40));
        if (pasted !== "nandu_tree_2_" + "x".repeat(19))
            throw new Error("ids: a pasted name became " + JSON.stringify(pasted));
        naming.text = "ids_boss";
        naming.rename();
        naming.ask("layer", "ids_boss");
        naming.rename();
        if (naming.opened)
            throw new Error("ids: confirming the same name left the rename dialog open");
        naming.destroy();
        const kid = layer("ids_kid")?.pointer ?? "";
        if (read(kid + "/parent") !== "ids_boss")
            throw new Error("ids: renaming a layer did not rewrite the parent of its child: " + page.editor.error);
        const clip = Qt.createComponent("SceneLayerClip.qml").createObject(page, {
            "owner": {
                "page": page,
                "current": layer("ids_kid")
            }
        });
        const copied = clip.copy();
        if (!copied || (copied.layers ?? []).length !== 1)
            throw new Error("ids: copying a layer gave " + JSON.stringify(copied));
        if (SceneClip.recognised("some other text") !== null || SceneClip.recognised(SceneClip.marker + "{}") !== null)
            throw new Error("ids: text that is not a copied layer was taken for one");
        if (!SceneClip.board.text.startsWith(SceneClip.marker))
            throw new Error("ids: copying did not write the layers as text for the clipboard");
        const shared = SceneClip.recognised(SceneClip.marker + JSON.stringify(copied));
        if (!shared || typeof shared.from !== "string")
            throw new Error("ids: the copied layers were not recognised as a payload");
        clip.paste();
        clip.destroy();
        if (!layer("ids_kid_2"))
            throw new Error("ids: pasting did not add a copy with a free id: " + page.editor.error);
        page.run("remove_layer", {
            "id": "ids_boss"
        });
        if (read(layer("ids_kid").pointer + "/parent") !== null)
            throw new Error("ids: removing a parent left its child following it");
        const clock = Qt.createComponent("SceneCanvasClock.qml").createObject(page, {
            "page": page
        });
        const phone = (page.view.screen_sizes ?? []).find(s => s.size[1] > s.size[0]);
        clock.canvas({
            "size": {
                "size": phone.size
            }
        });
        clock.canvas({
            "clock": {
                "fresh": true
            }
        });
        if (JSON.stringify(page.view.canvas?.size) !== JSON.stringify(phone.size) || read("/scene/clock/seed") !== null)
            throw new Error("ids: the canvas did not take a phone size and a fresh seed: " + page.editor.error);
        clock.canvas({
            "clock": {
                "max_fps": 48,
                "step": 300
            }
        });
        if (read("/scene/clock/max_fps") !== 48 || read("/scene/clock/step") !== 300 || !clock.rates.includes(48) || !clock.paces.includes(300) || clock.pace(60) !== App.tr("Every minute"))
            throw new Error("ids: the canvas clock did not take a frame cap and a pace, or does not list the ones the scene has: " + page.editor.error);
        clock.destroy();
        const sound = Qt.createComponent("SceneListens.qml").createObject(page, {
            "page": page
        });
        sound.hear("attack", 0.05, 0.02);
        sound.load();
        const heard = [read("/scene/audio/attack"), typeof read("/scene/audio/release"), sound.heard?.attack];
        page.run("canvas", {
            "audio": {
                "off": true
            }
        });
        sound.destroy();
        if (heard.join("|") !== "0.05|number|0.05" || read("/scene/audio") !== null)
            throw new Error("ids: the sound panel did not set how fast the scene hears, or did not go back to the sound system: " + heard.join("|") + " " + page.editor.error);
        while (page.view.history.done.length > steps)
            page.run("undo");
        Qt.createComponent("ScenePickCheck.qml").createObject(page, {
            "page": page
        }).exercise();
    }
}
