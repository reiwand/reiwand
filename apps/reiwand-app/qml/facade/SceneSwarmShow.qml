pragma Singleton

import QtQuick

QtObject {
    readonly property var kinds: ["emitters", "forces", "points", "colliders"]
    property var off: []

    function shown(kind) {
        return !off.includes(kind);
    }

    function flip(kind) {
        off = shown(kind) ? off.concat([kind]) : off.filter(other => other !== kind);
    }
}
