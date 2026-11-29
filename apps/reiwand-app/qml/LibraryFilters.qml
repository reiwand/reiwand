import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

SmallPanel {
    id: panel

    required property var bar
    readonly property var tagged: chips.terms.filter(term => term.startsWith("tag:"))
    readonly property real room: {
        const window = opener ? opener.Window.window : null;
        if (!window)
            return Look.smallPanel;
        const top = opener.mapToItem(null, 0, 0).y;
        const free = Math.max(top, window.height - top - opener.height);
        return Math.max(Look.buttonHeight * 2, free - Look.buttonHeight * 3 - Look.e4 * 6 - Look.tFoot * 3);
    }

    title: App.tr("Filters in %1", bar.names[bar.word])
    primary: App.tr("Close")
    first: chips
    width: Look.smallPanel * 1.6
    onAccepted: close()

    Connections {
        target: panel.opener

        function onYChanged() {
            if (panel.opened)
                Qt.callLater(panel.place);
        }
    }

    Connections {
        target: panel.bar

        function onHeightChanged() {
            if (panel.opened)
                Qt.callLater(panel.place);
        }

        function onYChanged() {
            if (panel.opened)
                Qt.callLater(panel.place);
        }
    }
    foot: [
        QQC2.Button {
            visible: panel.bar.chips !== ""
            flat: true
            icon.name: "x"
            text: App.tr("Clear the filters")
            onClicked: panel.bar.setChips("")
        },
        QQC2.Button {
            visible: panel.tagged.length === 1
            flat: true
            icon.name: "pencil-simple"
            text: App.tr("Rename tag…")
            onClicked: panel.bar.tools.renameTag(panel.tagged[0].slice(4).replace(/\x22/g, ""), panel.bar.filters)
        }
    ]

    Flickable {
        width: parent.width - 2 * parent.padding
        height: Math.min(chips.implicitHeight, panel.room)
        contentHeight: chips.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        QQC2.ScrollBar.vertical: QQC2.ScrollBar {
            policy: chips.implicitHeight > panel.room ? QQC2.ScrollBar.AlwaysOn : QQC2.ScrollBar.AsNeeded
        }

        FilterChips {
            id: chips

            width: parent.width - Look.e3
            keys: panel.bar.keys
            tags: panel.bar.tags
            kinds: panel.bar.word === 0 ? ["package", "assets"] : []
            query: panel.bar.chips
            onPicked: query => panel.bar.setChips(query)
        }
    }

    Text {
        width: parent.width - 2 * parent.padding
        text: App.tr("%1 match", panel.bar.total)
        font.family: Look.textFont
        font.pixelSize: Look.tFoot
        color: Look.mist
    }
}
