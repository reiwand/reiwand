import QtQuick
import QtQuick.Controls as QQC2

// The heart of a screen row: adds its wallpaper to the favorites or takes it out.
Command {
    id: heart

    required property var host
    readonly property string said: host.favorite ? i18n("Remove from favorites") : i18n("Add to favorites")

    enabled: host.item !== ""
    quiet: true
    glyph: host.favorite ? "heart-fill" : "heart"
    text: ""
    Accessible.name: said
    QQC2.ToolTip.visible: hovered
    QQC2.ToolTip.delay: 600
    QQC2.ToolTip.text: said
    onClicked: {
        const row = heart.host;
        const item = row.item;
        const next = !row.favorite;
        row.daemon.act("SetFavorite", [[item], next], "Library1", () => {
            if (row.item === item)
                row.details = Object.assign({}, row.details, {
                    "favorite": next
                });
        });
    }
}
