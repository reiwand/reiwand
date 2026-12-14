import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import "../look"

ColumnLayout {
    id: row

    required property var daemon
    property bool single: false
    required property string name
    required property var info
    readonly property string item: info.item ?? ""
    readonly property var playing: info.playlist ?? null
    readonly property string title: details.title || info.credit?.title || String(info.image ?? "").split("/").pop() || (item ? "" : i18n("Background color"))
    property string thumb
    readonly property string picture: thumb || (info.kind === "image" ? String(info.image ?? "") : "")
    property LeftOut reasons: LeftOut {}
    property var details: ({})
    property string animated
    readonly property var pkg: details.package ?? {}
    readonly property bool allowed: pkg.flash_disabled !== true
    readonly property bool favorite: details.favorite === true

    function load() {
        const item = row.item;
        if (!item)
            return;
        daemon.query("GetItem", [item], "Library1", reply => {
            if (row.item !== item)
                return;
            row.details = reply.item ?? {};
            row.animated = reply.about?.animated ?? "";
            daemon.query("Thumbnail", [item, [256, 512, 1024, 2048].find(size => size >= Math.max(row.width, 360) * Screen.devicePixelRatio) ?? 2048], "Library1", answer => {
                if (row.item === item)
                    row.thumb = answer[0] ?? "";
            });
        });
    }

    readonly property string meta: info.kind === "scene" ? i18n("Scene") : info.kind === "video" ? i18n("Video") : info.kind === "image" ? i18n("Image") : info.kind === "web" ? i18n("Web page") : info.kind === "color" ? i18n("Color") : ""
    readonly property string listed: playing ? i18n("List “%1” · %2 of %3", playing.name, playing.position + 1, playing.count).replace(/ · ([^·]+)$/, (all, place) => "\u00a0·\u00a0" + place.replace(/ /g, "\u00a0")) : ""
    readonly property string where: single ? (listed || meta) : [daemon.screen(name), listed].filter(part => part !== "").join("\n")

    spacing: Look.e2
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

    Item {
        Layout.fillWidth: true
        Layout.preferredHeight: width * 7 / 16
        visible: row.single

        Thumbnail {
            anchors.fill: parent
            radius: 0
            daemon: row.daemon
            item: row.item
            source: row.daemon.url(row.picture)
            animated: row.pkg.photosensitive === true && !row.allowed ? "" : row.daemon.url(row.animated)
            moving: row.daemon.state?.on_battery === false
            scene: false
            color: row.info.background || Look.nightHigh
        }

        TapHandler {
            onTapped: row.daemon.openApp("")
        }

        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                GradientStop {
                    position: 0.4
                    color: "transparent"
                }
                GradientStop {
                    position: 1
                    color: Look.night
                }
            }
        }
    }

    RowLayout {
        id: top

        Layout.fillWidth: true
        Layout.leftMargin: row.single ? Look.e4 : 0
        Layout.rightMargin: row.single ? Look.e4 : 0
        spacing: Look.e3

        Thumbnail {
            Layout.preferredWidth: 72
            Layout.preferredHeight: 40
            Layout.alignment: Qt.AlignTop
            visible: !row.single
            color: row.info.background || Look.nightHigh
            daemon: row.daemon
            item: row.item
            source: row.daemon.url(row.picture)
            animated: row.pkg.photosensitive === true && !row.allowed ? "" : row.daemon.url(row.animated)
            moving: row.daemon.state?.on_battery === false
            scene: row.info.kind === "scene"
        }

        ColumnLayout {
            id: words

            Layout.fillWidth: true
            spacing: 0

            Words {
                Layout.fillWidth: true
                text: row.title
                title: row.single
                lines: row.single ? 2 : 1
                font.pixelSize: row.single ? Look.tRow : Look.tBody
                font.weight: row.single ? Font.Bold : Font.DemiBold
                QQC2.ToolTip.visible: truncated && named.hovered
                QQC2.ToolTip.delay: 600
                QQC2.ToolTip.text: text

                HoverHandler {
                    id: named
                }
            }

            Words {
                Layout.fillWidth: true
                text: row.where
                soft: true
                lines: 2
                font.pixelSize: Look.tFoot
            }
        }
    }

    // Beside the words with one screen; under them with several, so a name has the width of the row.
    RowLayout {
        parent: row.single ? top : words
        Layout.alignment: row.single ? Qt.AlignVCenter : Qt.AlignRight
        spacing: Look.e3

        Transport {
            Layout.alignment: Qt.AlignVCenter
            visible: !row.single
            glyph: "skip-back"
            label: i18n("Previous")
            reason: row.playing !== null ? "" : i18n("No list on this screen")
            onClicked: off || row.daemon.act("Previous", [row.name], "Playlists1")
        }

        Transport {
            Layout.alignment: Qt.AlignVCenter
            visible: !row.single
            glyph: "skip-forward"
            label: i18n("Next")
            reason: row.playing !== null ? "" : i18n("No list on this screen")
            onClicked: off || row.daemon.act("Next", [row.name], "Playlists1")
        }

        Favorite {
            Layout.alignment: Qt.AlignVCenter
            host: row
        }
    }

    Notes {
        Layout.fillWidth: true
        Layout.leftMargin: row.single ? Look.e4 : Look.e1
        Layout.rightMargin: row.single ? Look.e4 : 0
        host: row
    }
}
