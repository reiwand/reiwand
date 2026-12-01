import QtQuick
import io.github.reiwand.app

QtObject {
    required property var page

    function read(pointer) {
        return JSON.parse(page.editor.value(pointer) || "null");
    }

    function exercise(check) {
        const at = "/scene/particles/flakes/emitters/0";
        const tools = Qt.createQmlObject("import QtQuick; QtObject { property var info; property var page; property var check; property string system: 'flakes'; function edit(what, args, gesture) { check.edit(what, args); info = check.ask(); } }", page);
        tools.page = page;
        tools.check = check;
        tools.info = check.ask();
        const emission = Qt.createComponent("SceneSwarmEmission.qml").createObject(page, {
                "tools": tools,
                "index": 0
            });
        const births = Qt.createComponent("SceneSwarmBirths.qml").createObject(page, {
                "emission": emission
            });
        if (read(at + "/births") !== "engine" || emission.written || births.table !== null)
            throw new Error("births: a new emitter does not say that the engine draws its births: " + JSON.stringify(read(at)));
        const file = page.editor.folder + "/sparks.csv";
        const rows = ["time,offset_x,offset_y,velocity_x,velocity_y,size,life,rotation,spin,frame,red,green,blue,alpha,random,depth,depth_speed", "0,10,0,0,-20,6,3,0,0,0,1,0.5,0.25,1,0.1,0,0", "0.5,-10,5,5,-30,4,2,45,10,0,1,1,1,0.5,0.9,0,0"];
        if (!App.writeText(App.url(file), rows.join("\n")))
            throw new Error("births: the table file could not be written");
        tools.edit("shape", {
                "emitter": 0,
                "shape": {
                    "point": [960, 100]
                }
            });
        births.edit({
                "file": file,
                "end": "stop"
            });
        const table = read(at + "/births");
        if (!emission.written || births.count !== 2 || table?.time[1] !== 0.5 || read(at + "/rate") !== 0)
            throw new Error("births: the table was not written or the panel does not show it: " + JSON.stringify(read(at)) + page.editor.error);
        births.edit({
                "end": "repeat",
                "period": 2
            });
        if (read(at + "/births/end") !== "repeat" || births.table.period !== 2)
            throw new Error("births: the table does not start over: " + JSON.stringify(read(at + "/births")));
        births.edit({});
        if (read(at + "/births") !== "engine" || emission.written)
            throw new Error("births: the emitter did not go back to the engine: " + JSON.stringify(read(at)));
        births.destroy();
        emission.destroy();
    }
}
