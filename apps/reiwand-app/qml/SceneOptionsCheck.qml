import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page
    property var sent: []
    readonly property var rows: [
        {
            "key": "stars",
            "kind": "bool",
            "label": "Stars",
            "value": true,
            "visible": true,
            "group": ""
        },
        {
            "key": "mood",
            "kind": "combo",
            "label": "Time of day",
            "value": "dusk",
            "visible": true,
            "group": "",
            "options": [
                {
                    "label": "Dusk",
                    "value": "dusk"
                },
                {
                    "label": "Night",
                    "value": "night"
                }
            ]
        }
    ]
    readonly property QtObject service: QtObject {
        signal updated(string topic)

        function tr(text) {
            return text;
        }

        function query(member, args, iface, done) {
            if (member === "GetSceneProperties")
                done({
                    "package": "dusk",
                    "fields": check.rows
                });
        }

        function act(member, args, iface, done) {
            check.sent = check.sent.concat([[member].concat(args).join(" ")]);
            if (done)
                done();
        }
    }

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function find(item, keep) {
        return keep(item) ? [item] : Array.from(item.children).reduce((all, child) => all.concat(find(child, keep)), []);
    }

    function exercise() {
        const controls = Qt.createComponent("SceneControls.qml").createObject(page, {
            "daemon": service,
            "output": "DP-1",
            "tools": false,
            "rows": true
        });
        must(controls !== null, "the piece SceneControls.qml does not load");
        try {
            const options = find(controls, item => item.field !== undefined && item.choices !== undefined);
            must(options.length === 2, "the options of a scene are not listed as rows: " + options.length);
            options[0].act();
            options[1].step(1);
            const wanted = ["SetSceneProperty DP-1 stars false", "SetSceneProperty DP-1 mood \"night\""];
            must(sent.join("|") === wanted.join("|"), "a switch or a choice of a scene is not sent to the service: " + sent.join("|"));
        } finally {
            controls.destroy();
        }
    }
}
