import QtQuick
import io.github.reiwand.app

QtObject {
    required property var page

    function find(item, name) {
        if (!item)
            return null;
        if (item.objectName === name)
            return item;
        for (const child of (item.children ?? []).concat(item.contentItem ? [item.contentItem] : [])) {
            const found = find(child, name);
            if (found)
                return found;
        }
        return null;
    }

    function shaped(widget, value) {
        const sent = [];
        const fake = {
            "run": (name, args) => sent.push(args),
            "editor": {
                "time": 0,
                "sweeping": false
            }
        };
        const field = {
            "source": "cursor",
            "widget": widget,
            "pointer": "/scene/x",
            "value": value
        };
        const tried = Qt.createComponent("SceneBindTry.qml").createObject(page, {
                "page": fake,
                "field": field
            });
        const items = [...Array(tried.count).keys()].map(i => tried.itemAt(i));
        const offered = items.some(item => item.objectName === "bindShape" && item.enabled);
        tried.destroy();
        const dialog = Qt.createComponent("SceneBindShape.qml").createObject(page, {
                "page": fake,
                "field": field
            });
        dialog.open();
        return {
            "offered": offered,
            "dialog": dialog,
            "sent": sent,
            "find": name => find(dialog.contentItem, name) ?? find(dialog, name)
        };
    }

    function exercise() {
        const n = shaped("number", {
                "cursor": "x",
                "invert": false,
                "scale": 0.005,
                "clamp": [0.2, 0.8]
            });
        if (n.find("shapeScale").text !== "0.005")
            throw new Error("bind: the scale of a link is shown as " + n.find("shapeScale").text);
        if (!n.offered)
            throw new Error("bind: a bound value has no way to shape its response");
        n.find("shapeInvert").toggle();
        n.find("shapeInvert").toggled();
        n.find("shapeScale").text = "2,5";
        n.find("shapeScale").editingFinished();
        n.find("shapeOffset").text = "";
        n.find("shapeOffset").editingFinished();
        n.find("shapeHigh").text = "0.1";
        n.find("shapeHigh").editingFinished();
        const said = JSON.stringify(n.sent);
        const wanted = JSON.stringify([{
                    "pointer": "/scene/x/invert",
                    "value": true
                }, {
                    "pointer": "/scene/x/scale",
                    "value": 2.5
                }, {
                    "pointer": "/scene/x/offset",
                    "value": null
                }, {
                    "pointer": "/scene/x/clamp",
                    "value": [0.1, 0.2]
                }]);
        if (said !== wanted)
            throw new Error("bind: the shape of a number was written as " + said);
        if (n.find("shapeLow").text !== "0.2")
            throw new Error("bind: the lowest kept value is not shown");
        n.dialog.destroy();
        const yes = shaped("bool", {
                "cursor": "inside",
                "invert": true
            });
        const turn = yes.find("shapeInvert");
        if (!yes.offered || !turn?.checked || turn.text.indexOf("yes") < 0 || yes.find("shapeScale").visible)
            throw new Error("bind: a yes/no value is not offered only to be turned around");
        yes.dialog.destroy();
    }
}
