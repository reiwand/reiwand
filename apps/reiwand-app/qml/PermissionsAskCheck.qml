import QtQuick

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function exercise() {
        const host = Qt.createQmlObject("import QtQuick; QtObject { property var inputs: ({}) }", check);
        const asking = Qt.createComponent("PermissionsAsk.qml").createObject(page, {
            "host": host
        });
        must(asking !== null, "the permission question does not load");
        const showing = scene => ({
                    "shown": {
                        "DP-1": {
                            "scene": scene,
                            "key": "",
                            "title": scene,
                            "undecided": scene === "plain" ? [] : ["pointer"]
                        }
                    }
                });
        host.inputs = showing("pond");
        must(asking.question.visible && asking.question.scene === "pond", "the question of the wallpaper on the screen does not open");
        host.inputs = showing("plain");
        must(!asking.question.visible, "the question of a wallpaper no longer shown stays open after it was changed to one that asks nothing");
        host.inputs = showing("sea");
        must(asking.question.visible && asking.question.scene === "sea", "the question does not follow the wallpaper now shown");
        host.inputs = showing("pond");
        must(asking.question.visible && asking.question.scene === "pond", "a question withdrawn without an answer is not asked again when its wallpaper comes back");
        asking.question.close();
        asking.destroy();
        host.destroy();
    }
}
