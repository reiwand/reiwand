import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ColumnLayout {
    id: about

    required property var info
    property string uid
    property var pkg: null
    property bool flash: true
    property bool rest: true
    readonly property bool asks: !!pkg && pkg.flash_disabled === true
    readonly property var links: info.links ?? []

    spacing: Look.e2

    ListRow {
        Layout.fillWidth: true
        visible: about.flash && about.info.photosensitive === true
        kind: "text"
        text: App.tr("Flashes or shows fast patterns")
        note: about.asks ? App.tr("This wallpaper flashes or shows fast patterns that can trigger seizures in people with photosensitive epilepsy. It is disabled, and lists skip it, until wallpapers that flash are allowed.") : App.tr("This wallpaper flashes or shows fast patterns that can trigger seizures in people with photosensitive epilepsy.")
        noteTone: "amber"
        words: about.asks && about.uid !== "" ? [
            {
                "text": App.tr("Allow wallpapers that flash…"),
                "icon": "dialog-ok-apply"
            }
        ] : []
        onWorded: allow.open()
    }

    QQC2.Label {
        Layout.fillWidth: true
        Layout.leftMargin: Look.rowSide
        Layout.rightMargin: Look.rowEnd
        visible: about.rest && text !== ""
        text: App.markup(about.info.description)
        textFormat: Text.StyledText
        wrapMode: Text.Wrap
        onLinkActivated: link => browsing.ask(link, null)
    }

    ListRow {
        id: linking

        Layout.fillWidth: true
        visible: about.rest && about.links.length > 0
        kind: "text"
        text: App.tr("Links")
        words: about.links.map(link => ({
                    "text": Labels.value(link.kind),
                    "icon": "internet-services"
                }))
        onWorded: index => browsing.ask(about.links[index].url, linking)
    }

    SmallPanel {
        id: allow

        title: App.tr("Allow wallpapers that flash?")
        text: App.tr("Wallpapers that flash or show fast patterns can trigger seizures in people with photosensitive epilepsy. Allow them only if that is safe for whoever sees your screens; every screen and list may then show them.")
        quiet: App.tr("Cancel")
        primary: App.tr("OK")
        onAccepted: App.act("SetOption", ["playback.allow_flashing", "true"])
    }

    SmallPanel {
        id: browsing

        property string url

        function ask(link, from) {
            url = link;
            opener = from;
            open();
        }

        title: App.tr("Open this address in the browser?")
        quiet: App.tr("Cancel")
        primary: App.tr("OK")
        onAccepted: Qt.openUrlExternally(url)

        QQC2.Label {
            width: browsing.width - 2 * Look.e4
            text: browsing.url
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
        }
    }
}
