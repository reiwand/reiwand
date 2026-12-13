pragma Singleton

import QtQuick
import QtCore as Core

QtObject {
    readonly property Core.Settings saved: Core.Settings {
        property bool light: false

        location: Core.StandardPaths.writableLocation(Core.StandardPaths.ConfigLocation) + "/reiwand/editor.conf"
        category: "look"
    }

    function toggle() {
        saved.light = !saved.light;
    }
}
