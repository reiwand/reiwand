import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function ask() {
        return JSON.parse(page.editor.rig("flakes", JSON.stringify({
            "particles": {
                "time": 0
            }
        })) || "null");
    }

    function edit(what, args) {
        page.run("particles", {
            [what]: Object.assign({
                "system": "flakes"
            }, args)
        });
    }

    function tend() {
        edit("collider", {
            "collider": {
                "bounds": {
                    "circle": {
                        "center": [960, 540],
                        "radius": 200,
                        "inside": true
                    }
                }
            }
        });
        edit("response", {
            "index": 0,
            "response": "stick"
        });
        edit("force", {
            "force": {
                "keep_distance": {
                    "target": "p1",
                    "distance": 80,
                    "strength": 3
                }
            }
        });
        edit("force", {
            "force": {
                "remap": {
                    "input": "age",
                    "in": [0, 4],
                    "output": "alpha",
                    "out": [1, 0]
                }
            }
        });
        edit("boids", {
            "boids": {
                "radius": 50
            }
        });
        edit("strand", {
            "strand": "rope",
            "settings": {
                "width": 5,
                "uv_by": "life"
            }
        });
        const shown = ask();
        if (shown.colliders[0]?.response !== "stick" || shown.keeps.length !== 1 || shown.boids?.radius !== 50 || shown.strands.rope?.width !== 5 || shown.strands.rope.uv_by !== "life" || shown.operators.length !== 1)
            throw new Error("particles: the handles do not show colliders, kept distances, flocks, operators and ropes");
        edit("strand", {
            "strand": "rope",
            "settings": {
                "width": {
                    "by_size": 1.5
                }
            }
        });
        const rope = ask().strands.rope;
        if (rope?.width?.by_size !== 1.5 || rope.uv_by !== "life")
            throw new Error("particles: a rope does not take its width by the size of its particles: " + JSON.stringify(rope));
        edit("strand", {
            "strand": "trail",
            "settings": {
                "look": "present"
            }
        });
        const trail = ask().strands.trail;
        if (trail?.look !== "present" || trail.length !== 32)
            throw new Error("particles: a trail does not take the present look: " + JSON.stringify(trail));
        edit("strand", {
            "strand": "trail",
            "off": true
        });
        SceneSwarmCensus.measure(page, "flakes", null);
        if (!(SceneSwarmCensus.census?.alive > 0) || SceneSwarmCensus.census.levels.length !== 4)
            throw new Error("particles: the budget does not count the particles");
        SceneLook.quality = "q1";
        SceneLook.again(page);
        const look = JSON.parse(page.editor.look || "{}");
        if (look.quality !== "q1" || look.restart !== 1)
            throw new Error("particles: the preview did not take the quality and the restart");
        SceneLook.quality = "q3";
        page.editor.look = "";
    }

    function exercise() {
        const rays = ask();
        if (typeof rays?.seed !== "number" || rays.sound !== 0)
            throw new Error("the rays have no seed or sound level: " + JSON.stringify(rays?.seed));
        page.editor.select("/scene/particles/flakes");
        page.run("particles", {
            "point": {
                "system": "flakes",
                "point": 1,
                "at": [400, 300]
            }
        });
        page.run("particles", {
            "shape": {
                "system": "flakes",
                "emitter": 0,
                "shape": {
                    "around": {
                        "axis": [0, 0, 1],
                        "at": "p1",
                        "count": 8,
                        "radius": 60
                    }
                }
            }
        });
        page.run("particles", {
            "remap": {
                "system": "flakes",
                "remap": {
                    "input": "random",
                    "in": [0, 1],
                    "output": "size",
                    "out": [2, 8]
                }
            }
        });
        const shown = ask();
        if (shown?.emitters[0]?.places?.length !== 8 || shown.remaps.length !== 1 || shown.points.length !== 2)
            throw new Error("particles: the handles of the system do not show its shape, remap and points");
        tend();
        const steps = page.view.history.done.length;
        Qt.createComponent("SceneSwarmPullCheck.qml").createObject(page, {
            "page": page
        }).exercise(check);
        Qt.createComponent("SceneSwarmNoiseCheck.qml").createObject(page, {
            "page": page
        }).exercise(check);
        Qt.createComponent("SceneEmitCheck.qml").createObject(page, {
            "page": page
        }).exercise(check);
        Qt.createComponent("SceneSwarmDepthCheck.qml").createObject(page, {
            "page": page
        }).exercise();
        Qt.createComponent("SceneKeptCheck.qml").createObject(page, {
            "page": page
        }).exercise();
        Qt.createComponent("SceneSwarmPanelsCheck.qml").createObject(page, {
            "page": page
        }).exercise();
        Qt.createComponent("SceneSwarmTreeCheck.qml").createObject(page, {
            "page": page
        }).exercise();
        Qt.createComponent("SceneSwarmStrokeCheck.qml").createObject(page, {
            "page": page
        }).exercise();
        Qt.createComponent("SceneWallGripCheck.qml").createObject(page, {
            "page": page
        }).exercise();
        while (page.view.history.done.length > steps)
            page.run("undo");
        page.editor.select("/scene/layers/1");
        for (let k = 0; k < 9; k++)
            page.run("undo");
    }
}
