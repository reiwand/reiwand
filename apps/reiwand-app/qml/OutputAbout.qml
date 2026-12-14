import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
    id: about

    required property var row
    required property var reasons
    readonly property var lost: row.info.left_out ?? []

    // A line of the foot, on the left edge of the rows' text and with the spacing of their notes.
    component Foot: SmallNote {
        Layout.leftMargin: Look.rowSide
        Layout.rightMargin: Look.rowEnd
        lineHeight: 1.35
        font: Qt.font({
            "family": Look.textFont,
            "pixelSize": Look.tFoot
        })
        color: Look.mist
    }

    spacing: Look.e2

    OutputNotes {
        Layout.fillWidth: true
        Layout.leftMargin: Look.rowSide
        Layout.rightMargin: Look.rowEnd
        info: about.row.info
        daemon: about.row.daemon
    }

    Foot {
        visible: about.row.pkg.photosensitive === true
        text: about.row.allowed ? about.row.daemon.tr("Flashes or shows fast patterns; you allowed it") : about.row.daemon.tr("Flashes or shows fast patterns that can trigger seizures")
        color: about.row.allowed ? Look.mist : Look.coral
    }

    PrivacyNotice {
        Layout.fillWidth: true
        Layout.leftMargin: Look.rowSide
        Layout.rightMargin: Look.rowEnd
        exposes: about.row.pkg.exposes ?? []
        reduced: about.row.info.sandbox === "reduced"
    }

    ListRow {
        Layout.fillWidth: true
        visible: about.row.mature
        kind: "text"
        text: about.row.daemon.tr("Mature content")
        note: about.row.daemon.tr("The picture is hidden")
        words: [
            {
                "text": about.row.daemon.tr("Show always")
            }
        ]
        onWorded: about.row.daemon.act("Confirm", [[about.row.item], "mature"], "Library1")
    }

    Foot {
        visible: about.row.credit !== null
        text: about.row.credit ? [about.row.credit.title, about.row.credit.attribution, about.row.credit.license].filter(t => t).join(" · ") : ""
    }

    ListRow {
        Layout.fillWidth: true
        visible: about.lost.length > 0
        kind: "text"
        text: about.row.daemon.tr("Effects left out")
        note: about.lost.map(l => about.reasons.text(l)).join(" · ")
        words: [
            {
                "text": about.row.daemon.tr("Try again")
            }
        ]
        onWorded: about.row.daemon.act("RetryEffects", [])
    }

    Foot {
        visible: about.row.info.particles === "cpu"
        text: about.row.daemon.tr("Its particles run on the processor, so fewer of them are shown")
    }

    Foot {
        visible: !!about.row.info.quality
        text: about.row.info.quality ? about.reasons.level(about.row.info, about.row.daemon.state) : ""
    }

    Foot {
        visible: about.row.info.shown_fit !== about.row.info.fit
        text: about.row.info.own_fit ? about.row.daemon.tr("This wallpaper has its own fit: %1", about.row.daemon.value(about.row.info.shown_fit)) : about.row.daemon.tr("This picture has its own placement: %1", about.row.daemon.value(about.row.info.shown_fit))
    }
}
