import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
    id: pickers

    required property var daemon
    property string output: ""
    property var info: ({})
    readonly property var options: daemon.state?.options ?? {}
    readonly property var hdr: info.hdr ?? null
    readonly property var hdrs: ["none", "auto", "on", "off"]
    readonly property var hdrWords: ({
            "auto": daemon.tr("Automatic"),
            "on": daemon.tr("Always"),
            "off": daemon.tr("Never")
        })
    readonly property var hdrWhy: ({
            "auto": daemon.tr("automatic"),
            "on": daemon.tr("chosen"),
            "off": daemon.tr("turned off"),
            "display": daemon.tr("this screen or the desktop offers no HDR"),
            "battery": daemon.tr("on battery"),
            "quality": daemon.tr("no HDR video and no scene with bright colors at the highest quality is shown")
        })
    function like(word) {
        return daemon.tr("Like every screen: %1", word ?? "");
    }

    spacing: Look.e2

    // With one screen the setting of every screen, in Advanced, is the only one.
    ListRow {
        Layout.fillWidth: true
        visible: (pickers.daemon.outputs ?? []).length > 1
        kind: "choice"
        text: pickers.daemon.tr("HDR")
        note: pickers.hdr ? (pickers.hdr.active ? pickers.daemon.tr("HDR is on: %1", pickers.hdrWhy[pickers.hdr.reason] ?? pickers.hdr.reason) : pickers.daemon.tr("HDR is off: %1", pickers.hdrWhy[pickers.hdr.reason] ?? pickers.hdr.reason)) : ""
        options: pickers.hdrs.map(value => value === "none" ? pickers.like(pickers.hdrWords[String(pickers.options["playback.hdr"])]) : pickers.hdrWords[value])
        current: Math.max(0, pickers.hdrs.indexOf(pickers.hdr?.own ?? "none"))
        onChosen: index => pickers.daemon.act("SetOption", ["playback.hdr." + pickers.output, pickers.hdrs[index]])
    }
}
