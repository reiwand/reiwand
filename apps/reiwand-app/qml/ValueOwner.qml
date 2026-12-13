import QtQuick

QtObject {
    id: owner

    property real reported: 0
    property real tolerance: 0.001
    property int patience: 3000
    property var send: (value, done) => done()
    property real wanted: NaN
    property real held: reported
    property bool busy: false
    property bool waiting: false
    property var sent: []
    property var stale: []
    readonly property bool owning: !isNaN(wanted)
    readonly property real value: owning ? wanted : held
    readonly property Timer quiet: Timer {
        interval: owner.patience
        onTriggered: owner.release(false)
    }

    function near(a, b) {
        return Math.abs(a - b) <= tolerance;
    }

    function set(next) {
        wanted = next;
        quiet.restart();
        if (busy)
            waiting = true;
        else
            push();
    }

    function push() {
        const next = wanted;
        busy = true;
        waiting = false;
        sent = sent.concat([next]);
        send(next, () => {
            busy = false;
            quiet.restart();
            if (waiting)
                push();
            else if (near(reported, wanted))
                release(true);
        });
    }

    function release(confirmed) {
        if (busy || waiting)
            return quiet.restart();
        held = confirmed ? wanted : reported;
        stale = confirmed ? sent.filter(v => !near(v, wanted)) : [];
        sent = [];
        wanted = NaN;
    }

    onReportedChanged: {
        if (owning) {
            if (!busy && !waiting && near(reported, wanted))
                release(true);
        } else if (!stale.some(v => near(v, reported))) {
            held = reported;
            stale = [];
        }
    }
}
