import QtQuick
import io.github.reiwand.app

QtObject {
    required property var page

    function expect(ok, what) {
        if (!ok)
            throw new Error(what + ": " + JSON.stringify(page.manifest));
    }

    function web() {
        page.manifestEdit("web", {
                "values": {
                    "preload": "app.js",
                    "background": "#102030",
                    "storage_kib": 128
                }
            });
        const set = page.manifest.web ?? {};
        expect(set.preload === "app.js" && set.background === "#102030" && set.storage_kib === 128, "the page settings were not kept");
        page.manifestEdit("web", {
                "clear": ["preload", "storage_kib"]
            });
        expect(page.manifest.web?.preload == null && page.manifest.web?.background === "#102030", "a page setting was not cleared");
    }

    function network() {
        page.manifestEdit("network", {
            "origins": ["https://API.example.org/"]
        });
        expect(page.manifest.permissions?.network?.allow?.[0] === "https://api.example.org" && page.manifest.inputs?.includes("network"), "an origin was not kept with the network input");
        page.manifestEdit("network", {
            "origins": ["https://api.example.org"],
            "remove": true
        });
        expect(page.manifest.permissions == null && !(page.manifest.inputs ?? []).includes("network"), "the last origin left the network input behind");
    }

    function inputs() {
        page.manifestEdit("inputs", {
            "inputs": ["audio", "pointer"],
            "add": true
        });
        expect((page.manifest.inputs ?? []).includes("audio") && page.manifest.inputs.includes("pointer"), "declared inputs were not kept");
        page.manifestEdit("inputs", {
            "inputs": ["audio", "pointer"],
            "remove": true
        });
        expect(!(page.manifest.inputs ?? []).includes("audio"), "a declared input was not removed");
    }

    function playback() {
        page.manifestEdit("playback", {
            "values": {
                "max_fps": 30,
                "volume": 0.4,
                "muted": true
            }
        });
        const set = page.manifest.playback ?? {};
        expect(set.max_fps === 30 && set.volume === 0.4 && set.muted === true, "the playback was not kept");
        page.manifestEdit("playback", {
            "clear": ["max_fps", "volume", "muted"]
        });
        expect(page.manifest.playback == null, "the playback was not cleared");
    }

    function preview() {
        const shown = Qt.createComponent("PackagePreview.qml").createObject(page, {
            "page": page
        });
        shown.rate(30);
        expect(JSON.parse(page.editor.look).fps === 30, "the frame rate of the preview was not kept");
        shown.rate(0);
        expect(JSON.parse(page.editor.look).fps == null, "the frame rate of the preview was not released");
        shown.destroy();
    }

    function properties() {
        const listed = Qt.createComponent("SceneProperties.qml").createObject(page, {
            "page": page
        });
        listed.add("folder");
        expect(page.manifest.properties?.folder_1?.type === "folder", "a folder property was not added to the page");
        expect(listed.properties.some(p => p.id === "folder_1"), "the property is not listed");
        const shown = Qt.createComponent("PackageInspector.qml").createObject(page, {
            "page": page
        });
        const boxes = (item, out) => {
            for (const child of item?.children ?? []) {
                if (child.checkable === true)
                    out.push(child);
                boxes(child, out);
            }
            return out;
        };
        const box = word => boxes(shown, []).find(b => b.text === SceneWords.value(word));
        expect(box("image")?.checked === true && box("audio")?.checked === false, "the boxes of the accepted files do not show what the folder accepts");
        box("audio").toggle();
        box("audio").toggled();
        expect(page.manifest.properties.folder_1.accept.join() === "image,audio", "ticking sounds did not add them to what the folder accepts");
        shown.destroy();
        page.run("remove", {
            "pointer": "/manifest/properties/folder_1"
        });
        listed.destroy();
    }

    function media() {
        const player = Qt.createComponent("PackageTrack.qml").createObject(page, {
            "page": page
        });
        player.change("title", "Made-up song");
        expect(SceneLook.media?.title === "Made-up song" && JSON.parse(page.editor.look).media?.title === "Made-up song", "the made-up track was not kept for the preview");
        expect(player.colors === null, "cover colors were read without a cover picture");
        SceneLook.media = null;
        SceneLook.preview(page);
        expect(JSON.parse(page.editor.look).media == null, "the made-up track was not released");
        player.destroy();
    }

    function lights() {
        const shown = Qt.createComponent("PackagePreview.qml").createObject(page, {
            "page": page
        });
        page.change("/manifest/permissions/rgb", true);
        expect(page.manifest.permissions?.rgb === true, "the page was not allowed to send colors to the lights");
        page.run("remove", {
            "pointer": "/manifest/permissions/rgb"
        });
        expect(page.manifest.permissions?.rgb !== true, "the permission for the lights was not removed");
        shown.destroy();
        const panel = Qt.createComponent("PackageInputs.qml").createObject(page, {
            "page": page
        });
        panel.lights(true);
        expect(page.manifest.permissions?.rgb === true, "the lights box of the inputs did not allow the lights");
        panel.lights(false);
        expect(page.manifest.permissions?.rgb !== true, "the lights box of the inputs did not take the permission back");
        panel.destroy();
    }

    function captures() {
        const button = Qt.createComponent("PackageCapture.qml").createObject(page, {
            "host": {
                "page": page,
                "field": {
                    "widget": "ref:animated"
                }
            },
            "webp": true
        });
        expect(!button.visible, "a web page offered to be drawn for its preview");
        button.destroy();
    }

    function exercise() {
        web();
        captures();
        Qt.createComponent("SceneTryCheck.qml").createObject(page, {
            "page": page
        }).exercise();
        lights();
        media();
        properties();
        preview();
        playback();
        inputs();
        network();
    }
}
