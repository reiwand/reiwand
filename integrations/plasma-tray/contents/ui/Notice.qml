import QtQuick
import QtQuick.Layouts
import "../look"

ColumnLayout {
    id: notice

    required property var daemon
    required property int screens
    property bool details: false
    readonly property bool broken: daemon.pollError !== ""

    visible: broken || screens === 0

    function useReiwand() {
        daemon.actionError = "";
        daemon.send({
            "service": "org.kde.plasmashell",
            "path": "/PlasmaShell",
            "iface": "org.kde.PlasmaShell",
            "member": "evaluateScript",
            "signature": "(s)",
            "arguments": ["var all = desktops(); for (var i = 0; i < all.length; i++) all[i].wallpaperPlugin = \"io.github.reiwand\";"]
        }, () => daemon.refresh("state"), reply => daemon.actionError = daemon.faults.logged(reply, i18n("Plasma did not take the change; choose Reiwand as the wallpaper type in the desktop settings.")));
    }
    spacing: Look.e2

    Glyph {
        name: notice.broken ? "warning" : "monitor"
        tone: notice.broken ? Look.coral : Look.mist
        Layout.alignment: Qt.AlignHCenter
        Layout.topMargin: Look.e4
    }

    Words {
        Layout.fillWidth: true
        text: notice.broken ? i18n("Reiwand's wallpaper service is not running") : i18n("No screen shows Reiwand")
        title: true
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
    }

    Command {
        Layout.alignment: Qt.AlignHCenter
        visible: !notice.broken
        glyph: "monitor"
        text: i18n("Use Reiwand on this desktop")
        onClicked: notice.useReiwand()
    }

    RowLayout {
        Layout.alignment: Qt.AlignHCenter
        visible: notice.broken
        spacing: Look.e2

        Command {
            glyph: "arrow-clockwise"
            text: i18n("Start it again")
            onClicked: notice.daemon.restart()
        }

        Command {
            quiet: true
            text: i18n("Details")
            onClicked: notice.details = !notice.details
        }
    }

    Words {
        Layout.fillWidth: true
        visible: notice.broken && notice.details
        text: notice.daemon.pollError
        soft: true
        font.pixelSize: Look.tFoot
        wrapMode: Text.Wrap
    }
}
