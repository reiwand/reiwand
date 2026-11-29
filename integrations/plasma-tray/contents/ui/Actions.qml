import QtQuick
import org.kde.plasma.core as PlasmaCore

QtObject {
    id: actions

    required property var daemon
    readonly property PlasmaCore.Action open: PlasmaCore.Action {
        text: i18n("Open Reiwand")
        icon.name: "io.github.reiwand-symbolic"
        priority: PlasmaCore.Action.HighPriority
        visible: actions.daemon.hasApp
        onTriggered: actions.daemon.openApp("")
    }
    readonly property PlasmaCore.Action settings: PlasmaCore.Action {
        text: i18n("Settings…")
        icon.name: "configure"
        visible: actions.daemon.hasApp
        onTriggered: actions.daemon.openApp("settings")
    }
    readonly property list<PlasmaCore.Action> list: [open, settings]
}
