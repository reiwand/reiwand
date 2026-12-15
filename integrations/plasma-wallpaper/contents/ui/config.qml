import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.plasma.workspace.dbus as DBus

ColumnLayout {
    id: page

    property var configDialog
    property var wallpaperConfiguration
    property bool hasApp: true
    property string problem: ""

    function bus(member, args, onReply, onError) {
        DBus.SessionBus.asyncCall({
            "service": "org.freedesktop.DBus",
            "path": "/org/freedesktop/DBus",
            "iface": "org.freedesktop.DBus",
            "member": member,
            "signature": args.length ? "(s)" : "()",
            "arguments": args
        }, onReply, onError);
    }

    function open(again) {
        problem = "";
        DBus.SessionBus.asyncCall({
            "service": "io.github.reiwand",
            "path": "/io/github/reiwand",
            "iface": "org.freedesktop.Application",
            "member": "Activate",
            "signature": "(a{sv})",
            "arguments": [
                {}
            ]
        }, () => {}, reply => {
            console.info("reiwand-wallpaper: " + (reply?.error?.name ?? "no reply") + ": " + (reply?.error?.message ?? ""));
            const failed = () => page.problem = i18nd("plasma_wallpaper_io.github.reiwand", "Reiwand could not be opened. Open it from the application menu, or use its icon in the system tray.");
            if (!again && String(reply?.error?.name ?? "").endsWith(".ServiceUnknown"))
                bus("ReloadConfig", [], () => page.open(true), failed);
            else
                failed();
        });
    }

    Component.onCompleted: bus("ListActivatableNames", [], reply => {
        const names = Array.from(reply.value ?? []).map(String);
        page.hasApp = names.includes("io.github.reiwand") || !names.includes("io.github.reiwand.Daemon");
    }, () => {})

    QQC2.Label {
        Layout.fillWidth: true
        text: i18nd("plasma_wallpaper_io.github.reiwand", "Reiwand is managed from its app, its icon in the system tray or the reiwand-ctl command.")
        wrapMode: Text.Wrap
    }

    QQC2.Button {
        visible: page.hasApp
        icon.name: "preferences-desktop-wallpaper"
        text: i18nd("plasma_wallpaper_io.github.reiwand", "Open Reiwand")
        onClicked: page.open(false)
    }

    QQC2.Label {
        Layout.fillWidth: true
        visible: text !== ""
        text: page.problem
        wrapMode: Text.Wrap
    }
}
