import QtQuick
import io.github.reiwand.app

// A stream that gives no picture leaves the canvas on its color for good: after a while without
// one, connect to it again once, then ask the service for a new stream, and say so in the log.
Timer {
    id: wait

    required property var canvas
    property int tries: 0
    readonly property var watched: canvas.stream

    // The service makes a stream again by itself (a GPU buffer it could not allocate, PipeWire back
    // after a restart) and says where it is now: the canvas follows it, or it would wait for the old one.
    readonly property Connections moved: Connections {
        function onChanged(topic, ids) {
            wait.follow(topic, ids);
        }

        target: App.backend
    }

    function follow(topic, ids) {
        const [output, node, serial] = topic === "stream" ? JSON.parse(ids) : [];
        const editor = canvas.page.editor;
        if (output === undefined || output !== editor.output)
            return;
        console.warn("the service made the stream of the canvas again; following it to node " + node);
        editor.node = Number(node);
        editor.serial = Number(serial);
    }

    onWatchedChanged: watched && restart()
    interval: 4000
    onTriggered: {
        if (!canvas.stream || canvas.stream.ready !== false) {
            tries = 0;
            return;
        }
        console.warn("the stream of the canvas gave no picture in " + interval / 1000 + " s; " + (tries === 0 ? "connecting again" : "asking for a new one"));
        tries++;
        if (tries === 1)
            canvas.connect();
        else {
            tries = 0;
            canvas.page.editor.restream();
        }
    }
}
