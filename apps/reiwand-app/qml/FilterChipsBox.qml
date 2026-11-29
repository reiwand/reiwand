import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Flickable {
    id: box

    property Item opener
    property real chrome: Look.buttonHeight * 3 + Look.e4 * 6 + Look.tFoot * 3
    property alias keys: chips.keys
    property alias query: chips.query
    property alias tags: chips.tags
    property alias kinds: chips.kinds
    readonly property alias chips: chips
    property real room: Look.smallPanel

    function measure() {
        const window = opener ? opener.Window.window : null;
        if (!window)
            return;
        const top = opener.mapToItem(null, 0, 0).y;
        const free = Math.max(top, window.height - top - opener.height);
        room = Math.max(Look.buttonHeight * 2, free - chrome);
    }

    signal picked(string query)

    height: Math.min(chips.implicitHeight, room)
    contentHeight: chips.implicitHeight
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    QQC2.ScrollBar.vertical: QQC2.ScrollBar {
        policy: chips.implicitHeight > box.room ? QQC2.ScrollBar.AlwaysOn : QQC2.ScrollBar.AsNeeded
    }

    FilterChips {
        id: chips

        width: box.width - Look.e3
        onPicked: query => box.picked(query)
    }
}
