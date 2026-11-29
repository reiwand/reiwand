import QtQuick
import io.github.reiwand.app

Item {
    id: reel

    property real aspect: 16 / 9
    property real unit: 1
    property bool calm: false
    property string nowUid: ""
    property string animated: ""
    property string playUid: ""
    property alias cards: cards
    property var last: null
    property var planned: null
    signal chosen(int offset)
    signal stepped

    function slots(state) {
        const found = [];
        const behind = state.behind ?? [];
        behind.forEach((item, at) => found.push([item, -(at + 1)]));
        if (state.candidate)
            found.push([state.candidate, 0]);
        (state.ahead ?? []).forEach((item, at) => found.push([item, at + 1]));
        return found;
    }

    function has(uid) {
        for (let at = 0; at < cards.count; at++)
            if (cards.get(at).uid === uid)
                return true;
        return false;
    }

    function step(steps) {
        let state = last;
        for (let left = Math.abs(steps); left > 0 && state && state.candidate; left--) {
            const ahead = state.ahead ?? [];
            const behind = state.behind ?? [];
            const next = steps > 0 ? ahead[0] : behind[0];
            state = next ? Object.assign({}, state, {
                "candidate": next,
                "ahead": steps > 0 ? ahead.slice(1) : [state.candidate].concat(ahead),
                "behind": steps > 0 ? [state.candidate].concat(behind) : behind.slice(1)
            }) : null;
        }
        if (!state)
            return;
        planned = (planned ?? last?.steps ?? 0) + steps;
        guard.restart();
        sync(state);
        stepped();
    }

    function refresh() {
        for (let at = 0; at < strip.children.length; at++)
            strip.children[at].fetch?.();
    }

    function answer(state) {
        if (guard.running && state.steps !== undefined && state.steps !== planned)
            return;
        planned = null;
        guard.stop();
        sync(state);
    }

    function sync(state) {
        last = state;
        const wanted = slots(state);
        for (let at = cards.count - 1; at >= 0; at--) {
            const row = cards.get(at);
            const slot = wanted.find(w => w[0].uid === row.uid);
            if (slot)
                cards.set(at, {
                    "json": JSON.stringify(slot[0]),
                    "offset": slot[1],
                    "gone": false
                });
            else
                cards.set(at, {
                    "offset": row.offset < 0 ? -3 : 3,
                    "gone": true
                });
        }
        for (const slot of wanted)
            if (!has(slot[0].uid))
                cards.append({
                    "uid": slot[0].uid,
                    "json": JSON.stringify(slot[0]),
                    "offset": slot[1],
                    "gone": false
                });
        sweep.restart();
    }

    function card(offset) {
        for (let at = 0; at < strip.children.length; at++)
            if (strip.children[at].offset === offset && !strip.children[at].gone)
                return strip.children[at];
        return null;
    }

    implicitHeight: Math.round(unit * PreviewLook.focusWidth / aspect)
    Accessible.role: Accessible.List
    Accessible.name: App.tr("Wallpapers")

    ListModel {
        id: cards
    }

    Timer {
        id: guard

        interval: PreviewLook.wait / 2
    }

    Timer {
        id: sweep

        interval: reel.calm ? 1 : PreviewLook.pace + 40
        onTriggered: {
            for (let at = cards.count - 1; at >= 0; at--)
                if (cards.get(at).gone)
                    cards.remove(at);
        }
    }

    Item {
        id: strip

        anchors.fill: parent

        Repeater {
            model: cards

            delegate: PreviewCard {
                aspect: reel.aspect
                unit: reel.unit
                calm: reel.calm
                home: strip.width / 2
                current: uid === reel.nowUid
                animated: offset === 0 ? reel.animated : ""
                playUid: offset === 0 && reel.playUid === uid ? reel.playUid : ""
                onClicked: offset => reel.chosen(offset)
            }
        }
    }
}
