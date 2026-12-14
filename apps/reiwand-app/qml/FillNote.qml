import QtQuick
import io.github.reiwand.app

QtObject {
    id: fill

    readonly property var lama: JSON.parse(maps.assets || "[]").find(asset => asset.inpaint)
    readonly property var runtime: JSON.parse(maps.assets || "[]").find(asset => asset.runtime)
    readonly property var kept: JSON.parse(maps.layers || "{}")
    readonly property var building: App.jobs.filter(job => job.kind === "layers" && (job.state === "queued" || job.state === "running"))
    readonly property bool installed: lama?.installed === true
    readonly property bool allowed: maps.allowed
    readonly property bool busy: maps.busy
    readonly property string error: maps.error
    readonly property bool verified: maps.note === "verified"
    readonly property real percent: maps.progress < 0 ? -1 : Math.round(100 * maps.progress)
    readonly property int sets: kept.sets ?? 0
    property bool rebuilding
    property bool fetching

    function download() {
        fetching = true;
        maps.fetchLama();
    }

    function check() {
        maps.verifyLama();
    }

    function remove() {
        maps.removeLama();
    }

    function rebuild() {
        rebuilding = true;
        maps.rebuildLayers();
    }

    readonly property DepthMaps maps: DepthMaps {

        Component.onCompleted: open("")
        onBusyChanged: {
            if (busy)
                return;
            fill.fetching = false;
            if (fill.rebuilding) {
                fill.rebuilding = false;
                App.act("Reload", []);
            }
        }
    }
}
