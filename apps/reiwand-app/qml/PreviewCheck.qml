import QtQuick
import io.github.reiwand.app

Timer {
    id: check

    required property var host
    property var shown: null
    property int step: 0
    property int tries: 0
    readonly property var empty: ({
            "model": 1,
            "serial": 2,
            "output": "DP-1",
            "active": false,
            "ended": null,
            "source": "library",
            "count": 1,
            "candidate": null,
            "now": null,
            "ahead": [],
            "behind": [],
            "plays": {
                "kind": "fade",
                "why": "general",
                "duration_ms": 600
            }
        })
    readonly property var calm: Object.assign({}, empty, {
        "active": true,
        "count": 2,
        "candidate": {
            "uid": "01J9Z0X9Z6Q7X4F3K5E1V0R1VD",
            "kind": "video",
            "title": "Waves"
        },
        "plays": {
            "kind": "fade",
            "why": "calm",
            "duration_ms": 600
        }
    })
    property real since: 0
    property int loaded: 0
    property int logged: 0
    property bool keyed: false
    property string moved: ""
    readonly property var stepping: Object.assign({}, empty, {
        "active": true,
        "count": 3,
        "behind": [check.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T0")],
        "candidate": check.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T1"),
        "ahead": [check.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T2")]
    })
    readonly property var stepped: Object.assign({}, stepping, {
        "behind": [check.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T1"), check.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T0")],
        "candidate": check.thumb("01J9Z0X9Z6Q7X4F3K5E1V0R1T2"),
        "ahead": []
    })
    readonly property var timing: [[() => check.again(calm), () => check.cancelled() && check.within(1400, 1900, "untouched")], [() => check.again(calm), () => {
                if (!check.keyed && Date.now() - check.since >= 1000) {
                    check.keyed = true;
                    shown.press(Qt.Key_Shift);
                }
                return check.cancelled() && check.within(2400, 2900, "with a key at 1 s");
            }], [() => {
                shown.quiet = 0;
                shown.left = -1;
                shown.closing = false;
                shown.take(stepping);
            }, () => [-1, 0, 1].every(at => shown.panel.reel.card(at) !== null)], [() => {
                check.loaded = check.loads();
                check.since = Date.now();
                shown.take(stepped);
            }, () => Date.now() - check.since > PreviewLook.pace * 3 && shown.candidate.title === "T2" && (check.loads() === check.loaded || check.fail("a step loaded the thumbnails again: " + check.loaded + " → " + check.loads()))], [() => shown.take(stepping), () => [-1, 0, 1].every(at => shown.panel.reel.card(at) !== null) && shown.candidate.title === "T1"], [() => {
                shown.playUid = "01J9Z0X9Z6Q7X4F3K5E1V0R1T1";
                shown.press(Qt.Key_Right);
                check.moved = (shown.panel.reel.card(0)?.item.title ?? "") + (shown.playUid === "" ? "" : " still playing T1");
            }, () => check.moved === "T2" || check.fail("the reel waits for the service before it moves: " + check.moved)], [() => check.apply(true), () => !shown.closing && shown.mode === "error" && shown.failure === "refused" && (Date.now() - check.since < 2000 || shown.left === -1)], [() => {}, () => Date.now() - check.since > 2000 && (shown.left === -1 || check.fail("a refused apply closed the window"))], [() => check.apply(false), () => !shown.closing && shown.mode === "error" && shown.failure !== "", 400], [() => {}, () => shown.left === 0], [() => {
                check.again(calm);
                shown.fail(new Error("no service"));
                shown.press(Qt.Key_Escape);
            }, () => shown.left === 0 || check.fail("Esc does not close the window while the service fails")]]
    readonly property var all: steps.concat(timing)
    readonly property var steps: [[() => {}, () => shown.began && shown.live && shown.mode === "normal" && shown.candidate.title === "Aurora" && shown.panel.reel.cards.count === 3 && shown.position === App.tr("%1 of %2", 2, 3) && shown.panel.hints.model.length === 3], [() => shown.press(Qt.Key_Right), () => shown.log.slice(-1)[0] === 'Browse ["DP-1","library",1]' && shown.candidate.title === "Waves" && shown.panel.reel.card(0).item.title === "Waves"], [() => shown.press(Qt.Key_Left), () => shown.log.slice(-1)[0] === 'Browse ["DP-1","library",-1]'], [() => {
                shown.scroll(-60);
                shown.scroll(-60);
            }, () => shown.log.slice(-1)[0] === 'Browse ["DP-1","library",1]' && shown.wheel === 0], [() => shown.scroll(120), () => shown.log.slice(-1)[0] === 'Browse ["DP-1","library",-1]'], [() => shown.panel.reel.card(1).clicked(1), () => shown.log.slice(-1)[0] === 'Browse ["DP-1","library",1]'], [() => shown.panel.reel.card(0).clicked(0), () => shown.log.slice(-1)[0] === 'BrowseApply ["DP-1",""]' && shown.left === 0], [() => {
                shown.left = -1;
                shown.heard("DP-1", calm);
            }, () => shown.calm && shown.candidate.title === "Waves"], [() => {
                shown.left = -1;
                shown.press(Qt.Key_Escape);
            }, () => shown.log.slice(-1)[0] === 'BrowseCancel ["DP-1"]' && shown.left === 0], [() => {
                shown.left = -1;
                shown.closing = false;
                shown.quiet = 150;
                shown.take(calm);
            }, () => shown.log.slice(-1)[0] === 'BrowseCancel ["DP-1"]' && shown.left === 0], [() => {
                shown.quiet = 0;
                shown.take(empty);
            }, () => shown.mode === "empty" && shown.panel.hints.model[0].text === App.tr("Open the library") && !shown.press(Qt.Key_Left) && shown.press(Qt.Key_Return) && shown.left === 3], [() => shown.fail({
                    "message": "no answer"
                }), () => shown.mode === "error" && shown.failure === "no answer" && shown.panel.hints.model.length === 2], [() => shown.press(Qt.Key_Return), () => shown.failure === "" && shown.live && shown.candidate.title === "Aurora" && shown.log.slice(-1)[0] === 'GetBrowse ["DP-1"]'], [() => {
                shown.left = -1;
                shown.press(Qt.Key_Return);
            }, () => shown.log.slice(-1)[0] === 'BrowseApply ["DP-1",""]' && shown.left === 0], [() => {
                shown.left = -1;
                shown.heard("DP-1", {
                    "output": "DP-1",
                    "active": false,
                    "ended": "expired"
                });
            }, () => shown.left === 0], [() => shown.warm.rest(), () => shown.warm.resting && !shown.visible && !shown.began && !shown.live && shown.playUid === ""], [() => shown.heard("DP-1", {
                    "output": "DP-1",
                    "active": false,
                    "ended": "expired"
                }), () => shown.warm.resting && !shown.visible], [() => shown.heard("DP-1", calm), () => !shown.warm.resting && shown.visible && shown.live && shown.candidate.title === "Waves"]]

    function thumb(uid) {
        return {
            "uid": uid,
            "kind": "image",
            "title": "T" + uid.slice(-1),
            "thumb": null
        };
    }

    function again(state) {
        check.keyed = false;
        shown.left = -1;
        shown.closing = false;
        shown.quiet = PreviewLook.rest;
        check.since = Date.now();
        check.logged = shown.log.length;
        shown.take(state);
    }

    function within(low, high, what) {
        const took = Date.now() - since;
        return took >= low && took <= high || fail("closed " + what + " after " + took + " ms, not between " + low + " and " + high);
    }

    function apply(refused) {
        shown.left = -1;
        shown.closing = false;
        shown.failure = "";
        shown.take(calm);
        check.since = Date.now();
        shown.press(Qt.Key_Return);
        shown.warm.round++;
        if (shown.closing)
            return check.fail("Enter closed the window before the service answered");
        if (refused)
            shown.fail(new Error("refused"));
    }

    function cancelled() {
        return shown.log.length > logged && shown.log.slice(-1)[0] === 'BrowseCancel ["DP-1"]';
    }

    function loads() {
        return [-2, -1, 0, 1, 2].map(at => shown.panel.reel.card(at)).reduce((sum, card) => sum + (card ? card.loads : 0), 0);
    }

    function fail(problem) {
        finish(problem);
    }

    function start() {
        host.waiting++;
        shown = Qt.createComponent("Preview.qml").createObject(null, {
            "output": "DP-1"
        });
        host.held = host.held.concat([check]);
        running = true;
    }

    function finish(problem) {
        running = false;
        host.waiting--;
        shown.destroy();
        host.held = host.held.filter(c => c !== check);
        if (problem)
            throw new Error("preview window: " + problem);
    }

    interval: 20
    repeat: true
    onTriggered: {
        if (!shown)
            return finish("the window did not load");
        if (!all[step][1]())
            return ++check.tries > (all[step][2] ?? 200) ? finish("step " + step + " (" + shown.mode + ") did not settle") : undefined;
        check.tries = 0;
        if (++step < all.length)
            return all[step][0]();
        finish("");
    }
}
