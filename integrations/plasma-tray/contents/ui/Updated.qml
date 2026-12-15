import QtQuick
import QtQuick.Layouts
import "../look"

ColumnLayout {
    id: updated

    required property var daemon

    readonly property bool flatpak: daemon.flatpakNewer
    readonly property bool copies: daemon.current.flatpak_commit != null
    property bool details: false

    visible: (daemon.stale || flatpak) && !daemon.later
    spacing: Look.e2

    Words {
        Layout.fillWidth: true
        text: i18n("Restart to finish the update")
        title: true
        wrapMode: Text.Wrap
    }

    RowLayout {
        spacing: Look.e2

        Command {
            glyph: "arrow-clockwise"
            text: i18n("Restart")
            onClicked: updated.flatpak && updated.daemon.probe ? updated.daemon.probe.restart() : updated.daemon.restartPlasma()
        }

        Command {
            quiet: true
            text: i18n("Later")
            onClicked: updated.daemon.later = true
        }

        Command {
            quiet: true
            text: i18n("Details")
            onClicked: updated.details = !updated.details
        }
    }

    Words {
        Layout.fillWidth: true
        visible: updated.details
        text: updated.flatpak ? i18n("Reiwand %1 is installed, but %2 is still running. Restart it to use the new one: the wallpaper plugin and this tray are refreshed, and Plasma starts again.", updated.daemon.installed, String(updated.daemon.current.version ?? "")) : updated.copies ? i18n("This tray is still %1 and the service runs %2: Plasma keeps its own copy of the wallpaper plugin and this tray. Restart Plasma to refresh the copies and load the new ones.", updated.daemon.loaded, String(updated.daemon.current.version ?? "")) : i18n("This tray still runs the version Plasma loaded when it started (%1; the service runs %2). Restart Plasma, or log out and in again, to load the new one.", updated.daemon.loaded, String(updated.daemon.current.version ?? ""))
        soft: true
        font.pixelSize: Look.tFoot
        wrapMode: Text.Wrap
    }
}
