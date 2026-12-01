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
            "quality_verdict": "",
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
            "quality_verdict": "fits"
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
            "quality_auto": "heavy",
            "left_out": ["a"]
        }, over))), cost + " It stays heavy at the lowest level, so frames may drop at every level. Effects left out to protect the graphics card stay out at every level: 1");
        verify(reasons.note(shown({
            "quality_auto": "heavy"
        })).startsWith("This scene draws more model triangles"));
        compare(reasons.note(shown({
            "quality_auto": "still"
        })), "");
        compare(reasons.note(shown({})), "");
    }

    function test_stats_are_label_and_value_pairs() {
        const timed = shown({
            "quality_frame_ms": 25,
            "quality_period_ms": 33.3,
            "quality_verdict": "lower",
            "fps": 30
        });
        compare(reasons.stats(timed, {
            "tier": "t2",
            "tier_measured": true
        }), [["Quality", "2 of 3"], ["Why", "chosen by you"], ["Graphics card", "class 2 of 3 (measured)"], ["GPU time", "25.0 ms a frame (target 33.3 ms)"], ["Level", "Goes down a level the next time it is out of sight"]]);
        compare(reasons.stats(shown({
            "quality_verdict": "measuring"
        }), {}), [["Quality", "2 of 3"], ["Why", "chosen by you"], ["GPU time", "not measured yet"], ["Level", "Being measured"]]);
        compare(reasons.stats({}, {}), []);
    }

    function test_the_note_of_a_slow_scene_is_not_a_statistic() {
        compare(reasons.note(shown({
            "quality_auto": "heavy"
        })).startsWith("This scene draws more model triangles"), true);
        compare(reasons.stats(shown({
            "quality_verdict": "lowest"
        }), {}).pop(), ["Level", "Keeps playing at the lowest level, with fewer frames a second"]);
        verify(typeof reasons.level === "undefined", "the sentence of the level is gone from the view");
    }

    LeftOut {
        id: reasons

        function i18n(text, ...values) {
            return values.reduce((done, value, at) => done.replace("%" + (at + 1), value), text);
        }
    }
}
