import QtQuick
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.workspace.dbus as DBus

PlasmoidItem {
    id: root

    readonly property Daemon daemon: Daemon {}
    readonly property Actions actions: Actions {
        daemon: root.daemon
    }
    readonly property bool paused: daemon.current.paused === true

    Plasmoid.icon: paused ? "io.github.reiwand-paused-symbolic" : "io.github.reiwand-symbolic"
    Plasmoid.status: consent.ask.inputs.length > 0 || ((daemon.stale || daemon.flatpakNewer) && !daemon.later) ? PlasmaCore.Types.NeedsAttentionStatus : PlasmaCore.Types.ActiveStatus
    Plasmoid.contextualActions: actions.list
    toolTipMainText: "Reiwand"
    toolTipSubText: daemon.lastError || (paused ? i18n("Paused") : "")
    fullRepresentation: Panel {
        daemon: root.daemon
    }
    Component.onCompleted: {
        daemon.loaded = Plasmoid.metaData.version;
        daemon.refresh();
    }
    onExpandedChanged: {
        if (root.expanded) {
            daemon.refresh();
            daemon.probe?.check();
            root.fullRepresentationItem?.opened();
        } else {
            root.fullRepresentationItem?.reset();
        }
    }

    Loader {
        source: "FlatpakProbe.qml"
        onLoaded: {
            item.listed.connect(version => root.daemon.installed = version);
            item.failed.connect(error => root.daemon.actionError = error || i18n("Reiwand could not be restarted; log out and in again"));
            root.daemon.probe = item;
            item.check();
        }
    }

    Timer {
        interval: 15 * 60 * 1000
        running: true
        repeat: true
        onTriggered: root.daemon.probe?.check()
    }

    DBus.SignalWatcher {
        service: "io.github.reiwand.Daemon"
        path: "/io/github/reiwand/Daemon"
        iface: "org.freedesktop.DBus.Properties"

        function dbusPropertiesChanged() {
            root.daemon.refresh("state");
        }
    }

    DBus.SignalWatcher {
        service: "io.github.reiwand.Daemon"
        path: "/io/github/reiwand/Daemon"
        iface: "io.github.reiwand.Daemon1"

        function dbusChanged(topic, ids, serial) {
            root.daemon.refresh(String(topic));
            root.daemon.updated(String(topic), Array.from(ids));
        }

        function dbusJobProgress() {
        }

        function dbusJobFinished() {
        }

        function dbusStreamChanged() {
        }
    }

    DBus.DBusServiceWatcher {
        watchedService: "io.github.reiwand.Daemon"
        onRegisteredChanged: {
            if (!registered)
                return;
            root.daemon.refresh();
            root.daemon.updated("library", []);
        }
    }

    Consent {
        id: consent

        width: 0
        height: 0
        opacity: 0
        daemon: root.daemon
        inputs: root.daemon.inputs
    }

    Timer {
        interval: 8000
        running: root.daemon.actionError !== ""
        onTriggered: root.daemon.actionError = ""
    }
}
