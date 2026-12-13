import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

Column {
    id: sublist

    property var model: []
    property string addText
    property string removeText: App.tr("Remove")
    property string otherText
    property string otherIcon
    property bool movable: false
    property bool choosable: false
    property var chosen: []
    property int anchor: -1
    property int keep: -1
    property int held: -1
    property alias head: top.data
    readonly property alias rows: repeater
    readonly property alias drag: drag

    signal removed(int index)
    signal added
    signal otherAdded
    signal reordered(int from, int to)
    signal picked(var indexes)
    signal chosenRemoved
    signal unchosen
    signal everything

    function tap(index, modifiers) {
        repeater.itemAt(index)?.forceActiveFocus(Qt.MouseFocusReason);
        if (modifiers & Qt.ShiftModifier && anchor >= 0)
            return picked(chosen.filter(at => at < Math.min(anchor, index) || at > Math.max(anchor, index)).concat(Array.from({
                "length": Math.abs(index - anchor) + 1
            }, (_, at) => Math.min(anchor, index) + at)));
        anchor = index;
        if (chosen.length > 0 || modifiers & (Qt.ControlModifier | Qt.ShiftModifier))
            picked(chosen.includes(index) ? chosen.filter(at => at !== index) : chosen.concat([index]));
    }

    function step(index, by, modifiers) {
        if (movable && modifiers & Qt.ControlModifier)
            return move(index, index + by);
        const next = index + by;
        if (choosable && modifiers & Qt.ShiftModifier && next >= 0 && next < repeater.count) {
            if (anchor < 0)
                anchor = index;
            return tap(next, Qt.ShiftModifier);
        }
        Keyboard.arrow(repeater.itemAt(index), by > 0);
    }

    function move(from, to) {
        if (!movable || to < 0 || to >= repeater.count || to === from)
            return;
        keep = to;
        reordered(from, to);
    }

    function refocus() {
        const at = Math.min(keep, repeater.count - 1);
        const item = repeater.itemAt(at);
        keep = -1;
        if (item) {
            item.forceActiveFocus(Qt.TabFocusReason);
            held = at;
        }
    }

    function owns(item) {
        for (let at = sublist; at; at = at.parent) {
            if (at === item)
                return true;
        }
        return false;
    }

    function settle() {
        if (keep < 0 && held >= 0 && !activeFocus && (!Window.activeFocusItem || owns(Window.activeFocusItem)))
            keep = held;
        if (keep >= 0)
            refocus();
    }

    onActiveFocusChanged: !activeFocus && Window.activeFocusItem && !owns(Window.activeFocusItem) && (held = -1)
    onModelChanged: Qt.callLater(settle)

    bottomPadding: Look.e2
    Accessible.role: Accessible.List

    Item {
        id: top

        width: sublist.width
        height: Math.max(0, ...Array.from(children).filter(child => child.visible).map(child => child.y + child.height + Look.e2))
    }

    SublistDrag {
        id: drag

        list: sublist
        visible: false
        onDropped: (from, to) => sublist.move(from, Math.max(0, Math.min(repeater.count - 1, to)))
    }

    Repeater {
        id: repeater

        model: sublist.model

        SublistRow {
            owner: sublist
        }
    }

    SublistFoot {
        sublist: sublist
    }
}
