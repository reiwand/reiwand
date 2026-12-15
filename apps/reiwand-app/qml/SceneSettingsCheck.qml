import QtQuick

QtObject {
    required property var page

    function fail(text) {
        throw new Error("properties: " + text);
    }

    function exercise() {
        const panel = page.settings;
        page.layout.reveal("options");
        panel.add("combo");
        const combo = page.view.properties.find(p => p.id === "combo_1");
        if (page.editor.selected !== "/manifest/properties/combo_1" || combo?.label !== "combo_1")
            fail("a new property is not selected or carries a label in the language of the desktop");
        panel.tools.row = combo;
        panel.tools.rename("weather");
        if (page.editor.selected !== "/manifest/properties/weather" || !page.fields.some(f => f.key === "options"))
            fail("the inspector stayed on the old id after a rename");
        page.run("set", {
            "pointer": "/scene/layers/0/visible",
            "value": {
                "prop": "weather",
                "map": {
                    "option_1": true
                }
            }
        });
        panel.tools.row = page.view.properties.find(p => p.id === "weather");
        panel.tools.remove();
        if (!page.editor.error.includes("/scene/layers/0/visible") || page.editor.selected !== "/manifest/properties/weather")
            fail("a property that a binding names was removed");
        page.run("undo");
        panel.tools.remove();
        if (page.editor.selected !== "/manifest" || page.view.properties.some(p => p.id === "weather"))
            fail("the inspector stayed on a removed property");
        for (let i = 0; i < 24; i++)
            panel.addPreset();
        const last = page.view.presets[page.view.presets.length - 1];
        if (page.editor.selected !== last.pointer || page.fields.find(f => f.key === "id")?.value !== last.id)
            fail("adding a preset selected another one");
        if (panel.list.footerItem?.parent !== panel.list.contentItem)
            fail("the presets do not scroll with the properties");
        guided(panel);
    }

    function guided(panel) {
        panel.add("combo");
        panel.add("combo");
        const ids = page.view.properties.map(p => p.id);
        const own = ids[ids.length - 1], other = ids[ids.length - 2];
        const pointer = "/manifest/properties/" + own + "/visible_if";
        const condition = Qt.createComponent("SceneCondition.qml").createObject(page, {
            "host": {"page": page, "field": {"pointer": pointer, "key": "visible_if", "value": ""}}
        });
        const offered = [condition.others.includes(other), condition.others.includes(own)];
        condition.which.currentIndex = condition.others.indexOf(other);
        condition.sign.currentIndex = 1;
        condition.wanted.text = "option_1";
        const built = condition.joined();
        condition.save(built);
        const kept = JSON.parse(page.editor.value(pointer) || "null");
        condition.destroy();
        if (offered.join() !== "true,false" || built !== other + " != 'option_1'")
            fail("a condition is written by hand instead of picked: " + offered.join() + " " + built);
        if (kept === null || JSON.stringify(kept) === "\"\"")
            fail("a picked condition was not saved: " + JSON.stringify(kept));
    }
}
