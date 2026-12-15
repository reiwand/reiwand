import QtQuick
import io.github.reiwand.app

ListRow {
    id: row

    required property var controls
    readonly property var daemon: controls.daemon
    property int changed: -1

    function count() {
        if (!visible)
            return;
        daemon.query("GetSceneProperties", [controls.name], "Daemon1", reply => {
            if (!row)
                return;
            const declared = reply.properties ?? {};
            const values = reply.values ?? {};
            const own = key => JSON.stringify(values[key] ?? null) !== JSON.stringify(declared[key].default ?? null);
            row.changed = Object.keys(declared).filter(own).length;
        }, () => row && (row.changed = -1));
    }

    visible: controls.host.tunable
    kind: "expand"
    objectName: "dynamic"
    text: controls.host.scene ? daemon.tr("Scene settings") : controls.host.info?.kind === "web" ? daemon.tr("Web settings") : daemon.tr("Video settings")
    value: changed < 0 ? "" : changed === 0 ? daemon.tr("As the author made it") : changed === 1 ? daemon.tr("1 setting changed") : daemon.tr("%1 settings changed", changed)
    onVisibleChanged: count()
    Component.onCompleted: count()

    Connections {
        target: row.daemon

        function onUpdated(topic) {
            if (["state", "profiles"].includes(topic))
                later.restart();
        }
    }

    Timer {
        id: later

        interval: 400
        onTriggered: row.count()
    }
}
