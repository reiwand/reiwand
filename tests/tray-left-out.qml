import QtQuick
import QtTest
import "plasmoid/contents/ui"

TestCase {
    function shown(info) {
        return Object.assign({
            "quality": "q2",
            "quality_reason": "user",
            "quality_cost": 0,
            "quality_budget": 0,
            "quality_auto": "",
            "quality_frame_ms": null,
            "quality_period_ms": null,
            "quality_step": "",
            "quality_pace": 1,
            "fps": 60,
            "left_out": []
        }, info);
    }

    function test_cost_notes() {
        const over = {
            "quality_cost": 6,
            "quality_budget": 4
        };
        const timed = {
            "quality_frame_ms": 25,
            "quality_period_ms": 16.7,
            "quality_step": "steady"
        };
        const cost = "This scene costs 6.0 units a frame at this level, more than the 4 this device is estimated to hold: frames may drop and battery use rise.";
        const slow = "Its frames take 25.0 ms on the graphics card, more than the 16.7 ms a frame has at 60 frames a second: frames drop and battery use rises.";
        compare(reasons.note(shown(Object.assign({
            "quality_auto": "lower"
        }, over))), cost + " Automatic quality would lower it.");
        compare(reasons.note(shown(Object.assign({
            "quality_auto": "lower"
        }, over, timed))), slow + " Automatic quality would lower it.");
        compare(reasons.note(shown(Object.assign({
            "quality_auto": ""
        }, over, timed))), "");
        compare(reasons.note(shown(Object.assign({
            "quality_auto": "stop",
            "left_out": ["a"]
        }, over))), cost + " Automatic quality would keep it still at its poster. Effects left out to protect the graphics card stay out at every level: 1");
        verify(reasons.note(shown({
            "quality_auto": "stop"
        })).startsWith("This scene draws more model triangles"));
        verify(reasons.note(shown({
            "quality_auto": "still"
        })).startsWith("This scene is too heavy for this device"));
        compare(reasons.note(shown({})), "");
    }

    function test_stats_are_label_and_value_pairs() {
        const timed = shown({
            "quality_frame_ms": 25,
            "quality_period_ms": 33.3,
            "quality_step": "halved",
            "quality_pace": 2,
            "fps": 30
        });
        compare(reasons.stats(timed, {
            "tier": "t2",
            "tier_measured": true
        }), [["Quality", "2 of 3 at 30 frames a second"], ["Why", "chosen by you"], ["Graphics card", "class 2 of 3 (measured)"], ["GPU time", "25.0 ms a frame (target 33.3 ms)"], ["Level", "Frame rate halved"]]);
        compare(reasons.stats(shown({
            "quality_step": "model"
        }), {}), [["Quality", "2 of 3"], ["Why", "chosen by you"], ["GPU time", "not measured yet"], ["Level", "Estimated, not measured yet"]]);
        compare(reasons.stats({}, {}), []);
    }

    function test_the_note_of_a_slow_scene_is_not_a_statistic() {
        compare(reasons.note(shown({
            "quality_auto": "still"
        })).startsWith("This scene is too heavy for this device"), true);
        verify(typeof reasons.level === "undefined", "the sentence of the level is gone from the view");
    }

    LeftOut {
        id: reasons

        function i18n(text, ...values) {
            return values.reduce((done, value, at) => done.replace("%" + (at + 1), value), text);
        }
    }
}
