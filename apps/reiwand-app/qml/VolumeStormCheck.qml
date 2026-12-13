import QtQuick
import io.github.reiwand.app

Timer {
    id: check

    required property var host
    property var probe: null
    property var service: null
    property real expect: 0
    property real first: 0

    function must(ok, text) {
        if (!ok)
            throw new Error("volume storm: " + text);
    }

    function sets() {
        return service.calls.filter(c => c.member === "SetVolume");
    }

    function start() {
        host.waiting++;
        host.held = host.held.concat([check]);
        service = Qt.createQmlObject("import QtQuick; QtObject { property var state: ({ volume: 0.5 }); property var calls: []; function act(member, args, iface, done, failed) { calls = calls.concat([{ member: member, args: args, done: done }]); } function tr(text) { return text; } }", check);
        probe = Qt.createComponent("OutputLoudness.qml").createObject(host.shell, {
            "z": 300,
            "x": 500,
            "y": 150,
            "host": {
                "sound": "here",
                "muted": false,
                "daemon": service
            }
        });
        const at = probe.slider.mapToItem(null, probe.slider.width / 2, probe.slider.height / 2);
        App.backend.pointer(3, at.x, at.y);
        for (let i = 0; i < 200; i++)
            App.backend.wheel(at.x, at.y, i % 3 === 2 ? -120 : 120);
        expect = probe.value;
        first = sets()[0]?.args[0] ?? -1;
        try {
            must(expect > 0.6, "200 turns of the wheel did not move the slider: " + expect);
            must(sets().length === 1, "200 turns of the wheel sent " + sets().length + " volumes at once instead of one at a time");
            service.state = {"volume": 0.2};
            service.state = {"volume": 0.9};
            must(Math.abs(probe.value - expect) < 1e-6, "an old volume coming back moved the slider: " + probe.value + " instead of " + expect);
        } catch (e) {
            finish();
            throw e;
        }
        running = true;
    }

    function finish() {
        running = false;
        probe?.destroy();
        App.backend.pointer(3, 5, 5);
        host.waiting--;
        host.held = host.held.filter(c => c !== check);
        check.destroy();
    }

    interval: 1500
    onTriggered: {
        try {
            service.state = {"volume": 0.3};
            must(Math.abs(probe.value - expect) < 1e-6, "an old volume coming back late moved the slider: " + probe.value + " instead of " + expect);
            sets()[0].done();
            must(sets().length === 2 && Math.abs(sets()[1].args[0] - expect) < 1e-6, "the last volume was not sent once the first answer came");
            service.state = {"volume": first};
            must(Math.abs(probe.value - expect) < 1e-6, "the echo of the first volume moved the slider");
            sets()[1].done();
            service.state = {"volume": expect};
            service.state = {"volume": first};
            must(Math.abs(probe.value - expect) < 1e-6, "an echo of a volume sent before the last one moved the slider after it settled: " + probe.value);
            service.state = {"volume": 0.42};
            must(Math.abs(probe.value - 0.42) < 1e-6, "a volume changed elsewhere is not followed: " + probe.value);
        } finally {
            finish();
        }
    }
}
