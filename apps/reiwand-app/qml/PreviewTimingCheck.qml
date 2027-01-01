import QtQuick
import io.github.reiwand.app

QtObject {
    id: timing

    required property var check
    readonly property var shown: check.shown
    readonly property var empty: check.empty
    readonly property var calm: check.calm
    property real since: 0
    property string loaded: ""
    property int logged: 0
    property bool keyed: false
    property int polled: 0
    property int retries: 0
    property string moved: ""
    readonly property var stepping: Object.assign({}, empty, {
        "active": true,
        "count": 3,
        "behind": [timing.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T0")],
        "candidate": timing.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T1"),
        "ahead": [timing.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T2")]
    })
    readonly property var stepped: Object.assign({}, stepping, {
        "behind": [timing.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T1"), timing.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T0")],
        "candidate": timing.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T2"),
        "ahead": []
    })
    readonly property var steps: [[() => {
                shown.warm.rest();
                timing.again(calm);
            }, () => timing.cancelled() && timing.within(1400, 1900, "untouched after it woke")], [() => shown.warm.rest(), () => shown.visibility === Window.Hidden || timing.fail("the window woken by the service stays on screen after it closed untouched")], [() => timing.again(calm), () => {
                if (!timing.keyed && timing.cancelled())
                    return timing.within(1400, 1900, "before its key") && timing.retry();
                if (!timing.keyed && Date.now() - timing.since >= 1000) {
                    shown.press(Qt.Key_Shift);
                    timing.mark();
                    timing.keyed = true;
                }
                return timing.cancelled() && timing.within(1400, 1900, "after a key at 1 s");
            }, 600], [() => {
                shown.quiet = 0;
                shown.left = -1;
                shown.closing = false;
                shown.take(stepping);
            }, () => [-1, 0, 1].every(at => shown.panel.reel.card(at) !== null)], [() => {
                timing.loaded = timing.loads();
                timing.since = Date.now();
                shown.take(stepped);
            }, () => Date.now() - timing.since > PreviewLook.pace * 3 && shown.candidate.title === "T2" && (timing.loads() === timing.loaded || timing.fail("a step loaded the thumbnails again: " + timing.loaded + " → " + timing.loads()))], [() => shown.take(stepping), () => [-1, 0, 1].every(at => shown.panel.reel.card(at) !== null) && shown.candidate.title === "T1"], [() => {
                shown.playUid = "01J9Z0X9Z6Q7X4F3K5E1V0R1T1";
                shown.press(Qt.Key_Right);
                timing.moved = (shown.panel.reel.card(0)?.item.title ?? "") + (shown.playUid === "" ? "" : " still playing T1");
                shown.take(Object.assign({}, timing.stepping, {
                    "steps": 0
                }));
                timing.moved += shown.panel.reel.card(0)?.item.title === "T2" ? "" : " bounced back";
            }, () => timing.moved === "T2" || timing.fail("the reel waits for the service before it moves: " + timing.moved)], [() => timing.apply(true), () => !shown.closing && shown.mode === "error" && shown.failure === Faults.told("", "refused") && (Date.now() - timing.since < 2000 || shown.left === -1)], [() => {}, () => Date.now() - timing.since > 2000 && (shown.left === -1 || timing.fail("a refused apply closed the window"))], [() => timing.apply(false), () => !shown.closing && shown.mode === "error" && shown.failure !== "", 400], [() => {}, () => shown.left === 0], [() => {
                timing.again(calm);
                shown.fail(new Error("no service"));
                shown.press(Qt.Key_Escape);
            }, () => shown.left === 0 || timing.fail("Esc does not close the window while the service fails")], [() => {
                timing.again(calm);
                shown.fail(new Error("gone"));
            }, () => shown.left === 0 && timing.within(7500, 9500, "with an error on screen"), 600]]

    function thumb(uid) {
        return {
            "uid": uid,
            "kind": "image",
            "title": "T" + uid.slice(-1),
            "thumb": null
        };
    }

    function again(state) {
        timing.keyed = false;
        shown.left = -1;
        shown.closing = false;
        shown.quiet = PreviewLook.rest;
        timing.mark();
        timing.logged = shown.log.length;
        shown.warm.resting ? shown.heard("DP-1", state) : shown.take(state);
    }

    function mark() {
        timing.since = Date.now();
        timing.polled = check.tries;
    }

    function retry() {
        if (++timing.retries > 5)
            return timing.fail("the window closed untouched before a key could reach it, " + timing.retries + " times");
        timing.again(calm);
        return false;
    }

    function within(low, high, what) {
        const took = Date.now() - since;
        const polls = check.tries - polled;
        return took >= low && polls * check.interval <= high || fail("closed " + what + " after " + took + " ms and " + polls + " polls of " + check.interval + " ms, not between " + low + " and " + high);
    }

    function apply(refused) {
        shown.left = -1;
        shown.closing = false;
        shown.failure = "";
        shown.take(calm);
        timing.since = Date.now();
        const applied = shown.log.filter(line => line.startsWith("BrowseApply")).length;
        shown.press(Qt.Key_Return);
        shown.warm.round++;
        if (shown.closing)
            return timing.fail("Enter closed the window before the service answered");
        shown.press(Qt.Key_Return);
        shown.press(Qt.Key_Right);
        if (shown.log.filter(line => line.startsWith("BrowseApply")).length !== applied + 1 || shown.log.slice(-1)[0].startsWith("Browse "))
            return timing.fail("Enter or an arrow while Apply waits sent more: " + shown.log.slice(-2));
        if (refused)
            shown.fail(new Error("refused"));
        else
            shown.heard("DP-1", Object.assign({}, calm));
    }

    function cancelled() {
        return shown.log.length > logged && shown.log.slice(-1)[0] === 'BrowseCancel ["DP-1"]';
    }

    function loads() {
        return [-2, -1, 0, 1, 2].map(at => shown.panel.reel.card(at)).filter(card => card).map(card => card.uid + " " + card.picture.source + " " + card.picture.sourceSize.width).sort().join(", ");
    }

    function fail(problem) {
        check.finish(problem);
    }
}
