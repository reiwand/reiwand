import QtQuick

Timer {
    id: restart

    required property var daemon
    property bool waiting: false

    function begin() {
        daemon.actionError = "";
        daemon.bus("NameHasOwner", ["io.github.reiwand.Daemon"], reply => reply.value === true ? ask() : wake(), () => wake());
    }

    function ask() {
        waiting = true;
        start();
        daemon.call("Restart", [], "Daemon1", () => settle(""), () => settle(i18n("The service could not start again. Try again in a minute.")));
    }

    function settle(error) {
        if (!waiting)
            return;
        waiting = false;
        stop();
        daemon.actionError = error;
    }

    function wake() {
        daemon.send({
            "service": "org.freedesktop.DBus",
            "path": "/org/freedesktop/DBus",
            "iface": "org.freedesktop.DBus",
            "member": "StartServiceByName",
            "signature": "(su)",
            "arguments": ["io.github.reiwand.Daemon", 0]
        }, () => daemon.refresh(), () => daemon.actionError = i18n("The service could not be started. It starts by itself when the wallpaper needs it; try again in a minute."));
    }

    interval: 5000
    onTriggered: settle(i18n("The service does not answer. It starts again by itself within a minute."))
}
