import QtQuick
import io.github.reiwand.app

Rectangle {
    id: review

    required property var page
    readonly property var builder: page.builder

    function bring() {
        const layout = page.layout;
        if (layout.parsed.chosen.factory !== "wallpaper")
            layout.chooseKey(layout.kits.indexOf("wallpaper") + 1);
        layout.reveal("review");
    }

    color: Look.night
    clip: true
    Component.onCompleted: builder.host = review
    Component.onDestruction: {
        if (builder && builder.host === review)
            builder.host = null;
    }
    onVisibleChanged: {
        if (!visible)
            return;
        builder.reload();
        builder.sign.refresh();
        builder.review.refresh();
    }
}
