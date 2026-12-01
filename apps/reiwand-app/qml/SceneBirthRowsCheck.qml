import QtQuick
import io.github.reiwand.app

QtObject {
    required property var page

    function exercise() {
        const tools = Qt.createComponent("SceneSwarmTools.qml").createObject(page, {
                "page": page,
                "system": "flakes"
            });
        tools.edit("shape", {
            "emitter": 0,
            "shape": {
                "point": [960, 100]
            }
        });
        tools.load();
        const dialog = Qt.createComponent("SceneSwarmBirthRows.qml").createObject(page, {
                "tools": tools,
                "emitter": 0
            });
        dialog.load();
        if (dialog.rows.length !== 1 || dialog.rows[0].count !== 10)
            throw new Error("births: a new table does not start with one group");
        dialog.add();
        dialog.put(1, "count", 3);
        dialog.put(1, "size", 4);
        dialog.put(0, "time", 2);
        if (dialog.rows[0].time !== 1 || dialog.rows[1].time !== 2)
            throw new Error("births: the groups are not kept in time order: " + JSON.stringify(dialog.rows.map(row => row.time)));
        dialog.save();
        tools.load();
        const written = JSON.parse(page.editor.value("/scene/particles/flakes/emitters/0/births") || "null");
        if (written?.time?.length !== 13 || written.time[0] !== 1 || written.size[0] !== 4 || written.size[3] !== 8)
            throw new Error("births: the groups were not written as births: " + JSON.stringify(written?.time));
        dialog.load();
        const again = dialog.rows.map(row => row.time + "x" + row.count);
        if (again.join() !== "1x3,2x10")
            throw new Error("births: a saved table reopens as other groups: " + again.join());
        dialog.remove(0);
        dialog.remove(0);
        if (dialog.fits)
            throw new Error("births: a table with no group can be saved");
        tools.edit("births", {
            "emitter": 0
        });
        if (page.editor.value("/scene/particles/flakes/emitters/0/births") !== "\"engine\"")
            throw new Error("births: the emitter did not go back to Reiwand");
        dialog.destroy();
        tools.destroy();
    }
}
