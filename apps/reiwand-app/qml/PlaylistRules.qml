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

    property var keys: []

    function dayNames() {
        const names = {};
        ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].forEach((day, at) => {
            const name = Qt.locale().dayName(at, Locale.LongFormat);
            names[day] = name.slice(0, 1).toLocaleUpperCase() + name.slice(1);
        });
        return names;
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

        model: (App.schema.rules ?? []).filter(field => rules.keys.length > 0 ? rules.keys.includes(field.key) : !["interval", "at", "order"].includes(field.key))

        PlaylistRule {
            rules: repeater.parent
        }
    }
}
