pragma Singleton

import QtQuick
import QtCore as Core

QtObject {
    readonly property Core.Settings saved: Core.Settings {
        property bool copy: false

        location: Core.StandardPaths.writableLocation(Core.StandardPaths.ConfigLocation) + "/reiwand/library.conf"
        category: "adding"
    }
}
