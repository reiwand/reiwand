import QtQuick
import io.github.reiwand.app

Column {
    id: rules

    required property var playlist
    readonly property var values: playlist.rules ?? {}
    readonly property int count: repeater.count
    readonly property alias rows: repeater

    signal ruled(string key, string value)

    readonly property var days: dayNames()

    function dayNames() {
        return {
            "Mon": App.tr("Mon"),
            "Tue": App.tr("Tue"),
            "Wed": App.tr("Wed"),
            "Thu": App.tr("Thu"),
            "Fri": App.tr("Fri"),
            "Sat": App.tr("Sat"),
            "Sun": App.tr("Sun")
        };
    }

    function shown(key) {
        const value = values[key];
        const named = key === "days" && Array.isArray(value) ? value.map(day => days[day] ?? day) : value;
        return Array.isArray(named) ? named.join(",") : named === null || named === undefined ? "" : String(named);
    }

    function set(key, value) {
        ruled(key, value);
        App.act("SetRule", [playlist.uid, key, value], "Playlists1");
    }

    spacing: Look.e2

    Repeater {
        id: repeater

        model: (App.schema.rules ?? []).filter(field => field.key !== "interval")

        PlaylistRule {
            rules: repeater.parent
        }
    }
}
