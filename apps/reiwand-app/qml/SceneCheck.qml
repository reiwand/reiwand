import QtQuick
import io.github.reiwand.app

QtObject {
    required property var page

    function dragged() {
        const panel = Qt.createComponent("SceneLayers.qml").createObject(page, {
            "page": page
        });
        const top = () => panel.layers.filter(layer => /^\/scene\/layers\/\d+$/.test(layer.pointer));
        const before = top();
        const moving = before.find(layer => !layer.locked);
        const onto = before.find(layer => layer.pointer !== moving.pointer);
        panel.drop(moving, onto);
        const after = top().find(layer => layer.id === moving.id);
        if (!after || after.pointer !== onto.pointer)
            throw new Error("dragging a layer did not move it: " + JSON.stringify(after));
        panel.drop(after, top().find(layer => layer.pointer === moving.pointer));
        const back = top().map(layer => layer.id).join();
        panel.destroy();
        if (back !== before.map(layer => layer.id).join())
            throw new Error("dragging a layer back did not restore the order: " + back);
    }

    function held() {
        return Array.from(page.children).concat(Array.from(page.contentItem.children));
    }

    function tidy(kept) {
        for (const item of held())
            if (!kept.includes(item)) {
                item.visible = false;
                item.destroy();
            }
    }

    function ran(check, method) {
        const kept = held();
        try {
            const made = Qt.createComponent(check).createObject(page, {
                "page": page
            });
            if ("reap" in made)
                made.reap = () => App.backend.reap();
            made[method ?? "exercise"]();
        } finally {
            tidy(kept);
        }
        App.backend.reap();
    }

    function exercise() {
        for (const kind of page.view.starters) {
            if (!App.backend.claim("scene." + kind))
                continue;
            page.editor.create(page.folder + "-" + kind, kind, "");
            page.run("add_layer", {
                "kind": "text"
            });
            page.change("/scene/layers/0/opacity", 0.5);
            page.run("keyframe", {
                "pointer": "/scene/layers/0/opacity",
                "time": 1,
                "value": 0.25,
                "ease": "in_out_sine"
            });
            page.run("duplicate_layer", {
                "id": "text"
            });
            page.run("lock", {
                "id": "text",
                "locked": true
            });
            page.run("hide", {
                "id": "text_copy",
                "hidden": true
            });
            page.run("solo", {
                "id": "text"
            });
            page.run("group", {
                "ids": ["text_copy"]
            });
            page.run("undo");
            page.run("redo");
            dragged();
            page.run("set", {
                "pointer": "/scene/timelines",
                "value": [
                    {
                        "id": "intro",
                        "duration": 2
                    }
                ]
            });
            page.run("set", {
                "pointer": "/scene/layers/0/opacity/timeline",
                "value": "intro"
            });
            const first = JSON.parse(page.editor.value("/scene/layers"))[0].id;
            for (const effect of ["vignette", "film_grain"])
                page.run("effects", {
                    "add": {
                        "layer": first,
                        "effect": effect
                    }
                });
            page.run("move", {
                "from": "/scene/layers/0/effects/1",
                "to": "/scene/layers/0/effects/0"
            });
            page.editor.select("/scene/layers/0/effects/0");
            if (page.editor.count("/scene/layers/0/effects") !== 2 || !page.fields.some(field => field.key === "effect" && field.value === "film_grain"))
                throw new Error(kind + ": the effects did not move");
            const density = () => JSON.parse(page.editor.value("/scene/layers/0/effect_density") || "null");
            if (density() !== "screen")
                throw new Error(kind + ": a layer given effects does not say they run on the screen");
            page.run("layer", {
                "effect_density": {
                    "layer": first,
                    "density": "picture"
                }
            });
            if (density() !== "picture")
                throw new Error(kind + ": the effects of a layer do not move to the texels of its picture");
            const last = key => JSON.parse(page.editor.value("/scene/layers/0/" + key) || "null");
            if (last("effect_edge") !== "exact" || last("effect_output") !== "premultiplied")
                throw new Error(kind + ": a layer given effects does not say how they are drawn at the end");
            page.run("layer", {
                "effect_edge": {
                    "layer": first,
                    "edge": "inset"
                }
            });
            page.run("layer", {
                "effect_output": {
                    "layer": first,
                    "output": "straight"
                }
            });
            if (last("effect_edge") !== "inset" || last("effect_output") !== "straight")
                throw new Error(kind + ": the last draw of the effects did not change");
            if (last("effect_plane") !== "screen" || last("effect_area") !== "canvas")
                throw new Error(kind + ": a layer given effects does not say where they run and what they see");
            page.run("layer", { "effect_plane": { "layer": first, "plane": "layer" } });
            if (last("effect_plane") !== "layer")
                throw new Error(kind + ": the effects did not move to the plane of the layer");
            page.run("layer", { "effect_area": { "layer": first, "area": "layer" } });
            if (last("effect_area") !== "layer")
                throw new Error(kind + ": the effects did not come to see the whole layer");
            page.editor.select("/scene/layers/0/opacity");
            if (!page.fields.some(field => field.key === "timeline" && field.value === "intro"))
                throw new Error(kind + ": the keyframes do not show their timeline");
            const steps = page.view.history.done.length;
            page.change("/scene/canvas/background", "#101010", true);
            page.change("/scene/canvas/background", "#202020", true);
            if (page.view.history.done.length !== steps + 1)
                throw new Error(kind + ": a drag took more than one undo step");
            page.editor.select("/scene/layers/0");
            if (kind !== "empty" && !page.fields.some(field => field.widget === "stops"))
                throw new Error(kind + ": gradient stops have no editor");
            if (kind === "particles") {
                page.editor.select("/scene/particles/flakes/emitters/0/shape/box");
                if (!page.fields.some(field => field.widget === "vec2"))
                    throw new Error(kind + ": the emitter box has no editor");
                ran("SceneSwarmCheck.qml");
                ran("SceneSwarmShowCheck.qml");
                ran("SceneShapingCheck.qml");
                ran("SceneLightsCheck.qml", "particles");
            }
            if (kind === "empty")
                for (const check of ["SceneMeshCheck.qml", "SceneHandleCheck.qml", "SceneTimingCheck.qml", "SceneScriptCheck.qml", "SceneMediaCheck.qml", "SceneTouchCheck.qml", "SceneBandCheck.qml", "SceneBindCheck.qml", "SceneBindMenusCheck.qml", "SceneBindShapeCheck.qml", "SceneProblemsCheck.qml", "SceneLevelCheck.qml", "SceneLightsCheck.qml", "SceneHearingCheck.qml", "SceneTextPasteCheck.qml", "SceneShaderCheck.qml", "SceneTransitionCheck.qml", "SceneMenuCheck.qml", "SceneLayerKeysCheck.qml"])
                    ran(check);
            if (kind === "parallax") {
                ran("SceneManifestCheck.qml");
                for (const check of ["SceneSettingsCheck.qml", "SceneTryCheck.qml", "SceneAuthorCheck.qml", "SceneImportCheck.qml", "SceneStatesCheck.qml"])
                    ran(check);
            }
            page.jump("/scene/layers/0/opacity");
            page.editor.seek(0.5, false);
            if (page.editor.error !== "" || page.view.problems.some(problem => !problem.warning))
                throw new Error(kind + ": " + (page.editor.error || JSON.stringify(page.view.problems)));
            App.backend.reap();
        }
        ran("SceneFrameCheck.qml");
        ran("SceneDocksCheck.qml");
        ran("SceneBoundsCheck.qml");
        ran("SceneBarsCheck.qml");
        page.editor.save();
        page.layout.reveal("options");
        page.editor.select("/manifest");
        page.layout.reveal("assets");
        page.builder.open();
        page.builder.close();
        page.use.apply("");
        if (!page.use.placing)
            throw new Error("setting the scene as the wallpaper did not start");
    }
}
