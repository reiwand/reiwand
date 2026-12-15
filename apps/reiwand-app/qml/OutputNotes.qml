import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
    id: notes

    required property var info
    required property var daemon
    readonly property var errors: notes.info.page_errors ?? []
    readonly property string errorText: {
        const last = notes.errors.slice(-1)[0] ?? "";
        if (notes.info.kind === "scene")
            return notes.daemon.tr("A script of the scene reported an error: %1", last);
        return notes.daemon.tr("The page reported an error and may not be drawing: %1", last);
    }
    readonly property var layering: Layers.onScreen(notes.info)
    readonly property string layerNote: Layers.note(layering)
    readonly property var stills: ({
            "cancelled": notes.daemon.tr("The picture stays still: building its depth layers was cancelled."),
            "software": notes.daemon.tr("The picture stays still: this computer draws with its processor, so depth movement is off. On, it moves in 8 steps at up to 15 frames per second."),
            "building_simple": notes.daemon.tr("The picture stays still until its depth layers are built. They are built with the simple fill because LaMa, which fills the hidden parts better, is not installed.")
        })
    readonly property var deeds: ({
            "cancelled": notes.daemon.tr("Try again"),
            "software": notes.daemon.tr("Turn on"),
            "building_simple": notes.daemon.tr("Download LaMa")
        })

    function act(still) {
        if (still === "cancelled")
            notes.daemon.act("RetryLayers", [String(notes.info.image ?? "")]);
        else if (still === "software")
            notes.daemon.act("SetOption", ["playback.software_parallax", "true"]);
        else if (still === "building_simple")
            Qt.createComponent("FillNote.qml").createObject(notes).download();
    }

    spacing: Look.e2

    QQC2.Label {
        Layout.fillWidth: true
        visible: notes.errors.length > 0
        wrapMode: Text.Wrap
        elide: Text.ElideRight
        maximumLineCount: 3
        text: notes.errorText
        textFormat: Text.PlainText
        color: Look.coral
        lineHeight: 1.35
        font: Qt.font({
            "family": Look.textFont,
            "pixelSize": Look.tFoot
        })
    }

    RowLayout {
        Layout.fillWidth: true
        visible: still.text !== ""
        spacing: Look.e2

        QQC2.Label {
            id: still

            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: notes.stills[notes.info.still ?? ""] ?? ""
            textFormat: Text.PlainText
            color: Look.mist
            lineHeight: 1.35
            font: Qt.font({
                "family": Look.textFont,
                "pixelSize": Look.tFoot
            })
        }

        QQC2.Button {
            flat: true
            text: notes.deeds[notes.info.still ?? ""] ?? ""
            onClicked: notes.act(notes.info.still ?? "")
        }
    }

    QQC2.Label {
        Layout.fillWidth: true
        visible: text !== ""
        wrapMode: Text.Wrap
        text: notes.layerNote
        textFormat: Text.PlainText
        color: notes.layering?.state === "failed" ? Look.coral : Look.mist
        lineHeight: 1.35
        font: Qt.font({
            "family": Look.textFont,
            "pixelSize": Look.tFoot
        })
    }

    ThinProgress {
        Layout.fillWidth: true
        value: notes.layerNote !== "" ? Layers.bar(notes.layering) : -1
    }
}
