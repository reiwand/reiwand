import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    property var stage: null

    function same(found, wanted, what) {
        if (found !== wanted)
            throw new Error(what + ": " + JSON.stringify(found) + " instead of " + JSON.stringify(wanted));
    }

    function shown(info) {
        return Object.assign({
            "quality": "q2",
            "quality_reason": "user",
            "quality_cost": 0,
            "quality_budget": 0,
            "quality_auto": "",
            "quality_frame_ms": null,
            "quality_period_ms": null,
            "quality_verdict": "",
            "fps": 60,
            "left_out": []
        }, info);
    }

    function notes() {
        const reasons = Qt.createComponent("LeftOut.qml").createObject(check, {
            "daemon": App
        });
        const cost = App.tr("This scene costs %1 units a frame at this level, more than the %2 this device is estimated to hold: frames may drop and battery use rise.", "6.0", "4");
        const slow = App.tr("Its frames take %1 ms on the graphics card, more than the %2 ms a frame has at %3 frames a second: frames drop and battery use rises.", "25.0", "16.7", 60);
        const lower = App.tr("Automatic quality would lower it.");
        const heavy = App.tr("It stays heavy at the lowest level, so frames may drop at every level.");
        const over = {
            "quality_cost": 6,
            "quality_budget": 4
        };
        const timed = {
            "quality_frame_ms": 25,
            "quality_period_ms": 16.7,
            "quality_verdict": "fits"
        };
        same(reasons.note(shown(Object.assign({
            "quality_auto": "lower"
        }, over))), cost + " " + lower, "an estimate over budget");
        same(reasons.note(shown(Object.assign({
            "quality_auto": "lower"
        }, over, timed))), slow + " " + lower, "frames measured too slow");
        same(reasons.note(shown(Object.assign({
            "quality_auto": ""
        }, over, timed))), "", "an estimate that measured frames disprove");
        same(reasons.note(shown(Object.assign({
            "quality_auto": "heavy",
            "left_out": ["the effect haze was left out: it is too slow for this graphics card", "the effect glow on sky was left out: its shader could not be checked", "the layer sky was left out: its pictures do not fit in the picture memory of this device together with the others shown", "the effect blur on sky was drawn with its lighter variant: the effects of the scene would do more than 4 units"]
        }, over))), [cost, heavy, App.tr("Effects left out to protect the graphics card stay out at every level: %1", 2)].join(" "), "a fixed level over a scene too heavy even at the lowest level");
        same(reasons.note(shown({
            "quality_auto": "heavy"
        })), App.tr("This scene draws more model triangles than this device holds: frames may drop and battery use rise at every level."), "model triangles alone");
        same(reasons.note(shown({
            "quality_auto": "still"
        })), "", "the word automatic quality no longer sends");
        same(reasons.note(shown({})), "", "a scene that fits");
        const steady = App.tr("Frames fit: the level holds.");
        same(reasons.timing(shown(timed)), App.tr("Measured GPU time: %1 ms a frame, for a target of %2 ms. %3", "25.0", "16.7", steady), "the measured time");
        same(reasons.timing(shown({
            "quality_verdict": "measuring"
        })), App.tr("GPU time not measured yet. %1", App.tr("Frames are being measured.")), "no measure yet");
        same(reasons.timing(shown({})), "", "other content");
        const lowered = reasons.timing(shown(Object.assign({}, timed, {
            "quality_verdict": "lower"
        })));
        same(lowered, App.tr("Measured GPU time: %1 ms a frame, for a target of %2 ms. %3", "25.0", "16.7", App.tr("Frames take longer than the target: the next time the scene is out of sight it goes down a level.")), "a lower level waits until unseen");
        const lowest = reasons.timing(shown(Object.assign({}, timed, {
            "quality_verdict": "lowest"
        })));
        same(lowest, App.tr("Measured GPU time: %1 ms a frame, for a target of %2 ms. %3", "25.0", "16.7", App.tr("Frames take longer than the target at the lowest level: the scene keeps playing, with fewer frames a second.")), "the lowest level keeps playing");
        reasons.destroy();
    }

    function lights(options) {
        const panel = Qt.createComponent("SettingsRgb.qml").createObject(stage.contentItem, {
            "options": options
        });
        if (!panel)
            throw new Error("SettingsRgb.qml did not load");
        const row = panel.coveredRow;
        const found = JSON.stringify([row.off, row.current, row.explain]);
        panel.destroy();
        return found;
    }

    function covered() {
        stage = Qt.createQmlObject("import QtQuick; Window { width: 640; height: 480; visible: true }", check);
        const off = App.tr("Pausing while a window covers the screen is off, so the covered wallpaper keeps drawing and the lights keep following it whatever you choose here.");
        const follow = App.tr("While the covered wallpaper pauses, the lights keep changing with the scene or page, which keeps running without being drawn, as long as the server has devices connected.");
        const paused = App.tr("While the covered wallpaper pauses, nothing is sent and nothing runs for the lights until it shows again.");
        same(lights({
            "pause.when_covered": false,
            "rgb.when_covered": "follow"
        }), JSON.stringify([true, 0, off]), "covered lights without the covered pause");
        same(lights({
            "rgb.when_covered": "follow"
        }), JSON.stringify([false, 0, follow]), "covered lights that follow");
        same(lights({
            "rgb.when_covered": "pause"
        }), JSON.stringify([false, 1, paused]), "covered lights that pause");
        stage.destroy();
    }

    function placed(info) {
        const row = Qt.createComponent("OutputRow.qml").createObject(stage, {
            "daemon": App,
            "name": "HDMI-A-1",
            "info": info,
            "playlists": [],
            "width": 640
        });
        const all = [];
        const walk = item => {
            all.push(item);
            for (const child of item.children)
                walk(child);
        };
        walk(row);
        const fit = all.find(item => item.kind === "choice" && item.text === App.tr("General fit"));
        const note = all.find(item => item.text === App.tr("This picture has its own placement: %1", App.value(info.shown_fit)));
        const found = [fit.visible, (App.schema.fits ?? [])[fit.current], note?.visible === true];
        row.destroy();
        return JSON.stringify(found);
    }

    function fits() {
        stage = Qt.createQmlObject("import QtQuick; Window { width: 640; height: 480; visible: true }", check);
        same(placed({
            "kind": "scene",
            "fit": "fit",
            "shown_fit": "fit"
        }), JSON.stringify([true, "fit", false]), "a scene shown with the fit of its screen");
        same(placed({
            "kind": "scene",
            "fit": "fill",
            "shown_fit": "center"
        }), JSON.stringify([true, "fill", true]), "a scene shown with its own placement");
        same(placed({
            "kind": "web",
            "fit": "fill",
            "shown_fit": "fill"
        }), JSON.stringify([false, "fill", false]), "a web page, which fills its screen whatever the fit");
        stage.destroy();
    }

    function exercise() {
        notes();
        covered();
        fits();
    }
}
