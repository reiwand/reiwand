import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Flickable {
    id: scroll

    required property var page
    default property alias content: lower.data
    readonly property alias lower: lower
    property real deep
    readonly property bool placed: page.bandLow > 0 && page.band.width > 0
    readonly property bool over: deep > height + 1
    readonly property Item focused: Window.activeFocusItem

    function inside(item) {
        for (let up = item; up; up = up.parent)
            if (up === lower)
                return true;
        return false;
    }

    function cardOf(item) {
        for (let up = item; up && up !== lower; up = up.parent)
            if (up.objectName === "libraryCard")
                return up;
        return null;
    }

    function reveal() {
        if (!over || !inside(focused)) {
            contentY = Math.max(0, Math.min(contentY, contentHeight - height));
            return;
        }
        const at = focused.mapToItem(contentItem, 0, 0);
        const card = cardOf(focused);
        const end = card ? card.mapToItem(contentItem, 0, card.height).y : at.y + focused.height;
        const bottom = Math.max(at.y + focused.height, Math.min(end, at.y + height - Look.e4));
        let y = contentY;
        if (bottom + Look.e4 > y + height)
            y = bottom + Look.e4 - height;
        if (at.y - Look.e4 < y)
            y = at.y - Look.e4;
        contentY = Math.max(0, Math.min(y, contentHeight - height));
    }

    function roll(dx, dy) {
        if (!over || dy === 0 || Math.abs(dx) > Math.abs(dy))
            return false;
        const y = Math.max(0, Math.min(contentY - dy / 2, contentHeight - height));
        if (Math.abs(y - contentY) < 0.5)
            return false;
        contentY = y;
        return true;
    }

    visible: page.opened === ""
    x: (placed ? page.band.x : 0) - Look.margin
    y: (placed ? page.band.y : 0) - Look.ringRoom
    width: (placed ? page.band.width : page.width) + 2 * Look.margin
    height: page.height - y
    contentWidth: width
    contentHeight: over ? deep + Look.e4 : height
    interactive: over
    clip: over
    boundsBehavior: Flickable.StopAtBounds
    onFocusedChanged: reveal()
    onContentHeightChanged: Qt.callLater(reveal)
    onHeightChanged: Qt.callLater(reveal)

    QQC2.ScrollBar.vertical: QQC2.ScrollBar {
        policy: scroll.over ? QQC2.ScrollBar.AlwaysOn : QQC2.ScrollBar.AlwaysOff
    }

    Item {
        id: lower

        x: Look.margin
        y: Look.ringRoom
        width: scroll.placed ? scroll.page.band.width : scroll.page.width
        height: scroll.placed ? scroll.page.band.height : scroll.page.height
    }
}
