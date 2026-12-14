import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: row

    required property var daemon
    required property string name
    required property var info
    required property var playlists
    readonly property string item: info.item ?? ""
    readonly property var playing: info.playlist ?? null
    readonly property var credit: info.credit ?? null
    readonly property var fits: daemon.schema.fits ?? []
    readonly property bool scene: info.kind === "scene"
    readonly property bool tunable: scene || info.kind === "web" || (info.kind === "video" && pkg.kind === "video")
    readonly property string sound: info.sound ?? ""
    readonly property bool muted: daemon.state?.muted === true
    property string thumb
    property var details: ({})
    property string animated
    readonly property string title: name === "" ? App.tr("Every screen") : item === "" && !info.image ? App.tr("Background color") : details.title ?? App.tr("A file")
    readonly property var pkg: details.package ?? {}
    readonly property var confirmed: pkg.confirmed ?? []
    readonly property bool favorite: details.favorite === true
    readonly property bool mature: pkg.content === "mature" && !confirmed.includes("mature") && daemon.state?.options?.["library.show_mature"] !== true
    readonly property bool allowed: pkg.flash_disabled !== true

    LeftOut {
        id: reasons
        daemon: row.daemon
    }
    function load() {
        const item = row.item;
        if (!item)
            return;
        daemon.query("GetItem", [item], "Library1", reply => {
            if (!row || row.item !== item)
                return;
            row.details = reply.item ?? {};
            row.animated = reply.about?.animated ?? "";
            daemon.query("Thumbnail", [item, 256], "Library1", answer => {
                if (!row)
                    return;
                if (row.item === item)
                    row.thumb = answer[0] ?? "";
            });
        });
    }

    onItemChanged: {
        thumb = "";
        animated = "";
        details = {};
        Qt.callLater(load);
    }
    Component.onCompleted: Qt.callLater(load)

    Connections {
        target: row.daemon

        function onUpdated(topic, ids) {
            if (topic !== "library")
                return;
            if (ids.includes(row.item))
                row.load();
            else if (ids.length === 0)
                settle.restart();
        }
    }

    Timer {
        id: settle

        interval: 1000
        onTriggered: row.load()
    }

    spacing: Look.e3

    RowLayout {
        Layout.fillWidth: true
        Layout.leftMargin: Look.rowSide
        Layout.rightMargin: Look.rowEnd
        spacing: Look.e4

        Thumbnail {
            Layout.preferredWidth: Look.e4 * 6
            Layout.preferredHeight: Look.e4 * 4
            visible: row.item !== ""
            daemon: row.daemon
            item: row.item
            source: row.daemon.url(row.thumb)
            mature: row.mature
            animated: row.pkg.photosensitive === true && !row.allowed ? "" : row.daemon.url(row.animated)
            moving: !(row.daemon.state?.on_battery ?? false)
            scene: row.scene
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            spacing: Look.e1

            Text {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: row.title
                textFormat: Text.PlainText
                font.family: Look.titleFont
                font.pixelSize: Look.tValue
                font.weight: Font.Bold
                color: Look.frost
            }

            Text {
                Layout.fillWidth: true
                visible: text !== ""
                wrapMode: Text.Wrap
                text: row.name === "" ? "" : row.info.error || (row.playing ? row.daemon.tr("List “%1” · %2 of %3", row.playing.name, row.playing.position + 1, row.playing.count) : "")
                textFormat: Text.PlainText
                font.family: Look.textFont
                font.pixelSize: Look.tFoot
                color: row.info.error ? Look.coral : Look.mist
            }
        }
    }

    OutputControls {
        Layout.fillWidth: true
        host: row
    }

    OutputAbout {
        Layout.fillWidth: true
        visible: row.name !== ""
        row: row
        reasons: reasons
    }
}
