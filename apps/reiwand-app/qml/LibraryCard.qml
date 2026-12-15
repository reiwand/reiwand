import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Column {
    id: card

    objectName: "libraryCard"

    required property var page
    readonly property var entry: page.entry
    readonly property alias copy: copy
    readonly property alias unread: unread
    readonly property alias deeds: deeds
    readonly property alias more: more
    readonly property alias put: put
    readonly property Item hints: applicationWindow()?.shell?.hints ?? null

    function named(item, name) {
        if (!item || item.objectName === name)
            return item;
        for (let i = 0; i < item.children.length; i++) {
            const found = named(item.children[i], name);
            if (found)
                return found;
        }
        return null;
    }

    function inside(item) {
        for (let at = item; at; at = at.parent)
            if (at === card)
                return true;
        return false;
    }

    function leave(event) {
        const from = card.Window.activeFocusItem;
        const controls = !from || inside(from.nextItemInFocusChain(true)) ? null : named(card.Window.contentItem, "nowControls");
        const first = controls?.visible ? controls.first() : null;
        event.accepted = !!first;
        if (first)
            first.forceActiveFocus(Qt.TabFocusReason);
    }
    readonly property bool crowds: {
        const seen = [card.Window.width, card.Window.height, card.x, card.y, deeds.width, more.open, more.height, hints ? hints.x + hints.y + hints.width + hints.height : 0];
        for (let up = card.parent; up; up = up.parent)
            seen.push(up.x, up.y);
        if (!hints || !card.visible || seen.length === 0)
            return false;
        const near = item => {
            const at = hints.mapToItem(item, 0, 0);
            return at.x < item.width + Look.e4 && at.y < item.height && at.y + hints.height > 0;
        };
        return near(deeds) || (more.visible && more.open && near(more));
    }
    readonly property bool hurt: !!entry && (entry.missing === true || String(entry.broken ?? "") !== "")
    readonly property string main: put.button.text

    function said(entry) {
        const gone = entry.missing === true;
        if (unread.lost)
            return entry.kind === "scene" ? App.tr("This version of Reiwand cannot read this scene") : App.tr("This version of Reiwand cannot read this wallpaper");
        switch (entry.kind) {
        case "image":
            return gone ? App.tr("Could not open this picture: the file is missing") : App.tr("Could not open this picture: the file is damaged");
        case "video":
            return gone ? App.tr("Could not open this video: the file is missing") : App.tr("Could not open this video: the file is damaged");
        case "scene":
            return gone ? App.tr("Could not open this scene: the file is missing") : App.tr("Could not open this scene: the file is damaged");
        }
        return gone ? App.tr("Could not open this wallpaper: the file is missing") : App.tr("Could not open this wallpaper: the file is damaged");
    }

    spacing: Look.e3
    function claim() {
        if (crowds)
            page.crowder = card;
        else if (page.crowder === card)
            page.crowder = null;
    }

    onCrowdsChanged: claim()
    Component.onCompleted: {
        claim();
        page.putter = put;
    }
    Component.onDestruction: {
        if (page && page.crowder === card)
            page.crowder = null;
        if (page && page.putter === put)
            page.putter = null;
    }

    TextMetrics {
        id: sixty

        font.family: Look.fixedFont
        font.pixelSize: Look.tKey
        text: "0".repeat(60)
    }

    Note {
        id: said

        visible: card.hurt
        tone: "coral"
        text: card.entry ? card.said(card.entry) : ""
    }

    Row {
        id: deeds

        spacing: Look.e3

        LibraryPut {
            id: put

            page: card.page
            uid: card.entry ? String(card.entry.uid) : ""
            hurt: card.hurt
        }

        QQC2.Button {
            flat: true
            anchors.verticalCenter: parent.verticalCenter
            text: App.tr("Options")
            icon.name: "caret-right"
            LayoutMirroring.enabled: true
            onClicked: card.page.open(card.entry.uid)
            Keys.onTabPressed: event => card.leave(event)
        }

        QQC2.Button {
            id: copy

            visible: !card.hurt && !!card.entry && card.entry.kind === "scene"
            flat: true
            anchors.verticalCenter: parent.verticalCenter
            text: App.tr("Edit a copy…")
            icon.name: "edit-copy"
            onClicked: card.page.covers.menu.copy(card.entry.uid)
            Keys.onTabPressed: event => card.leave(event)
        }

        QQC2.Button {
            id: remove

            visible: card.hurt
            flat: true
            anchors.verticalCenter: parent.verticalCenter
            text: App.tr("Remove from the library…")
            onClicked: confirm.open()
            Keys.onTabPressed: event => card.leave(event)
        }

        LibraryUnread {
            id: unread

            anchors.verticalCenter: parent.verticalCenter
            entry: card.entry
            hurt: card.hurt
        }
    }

    Details {
        id: more

        width: Math.max(said.implicitWidth, deeds.implicitWidth, Math.min(sixty.width + 2 * Look.e3, card.Window.width / 2))
        visible: card.hurt && String(card.entry.broken ?? "") !== ""
        details: Faults.told("", card.entry ? card.entry.broken ?? "" : "")
    }

    SmallPanel {
        id: confirm

        opener: remove
        title: App.tr("Remove “%1” from the library?", card.entry ? card.entry.title ?? "" : "")
        text: App.tr("The file stays where it is.")
        primary: App.tr("Remove")
        primaryIcon: "trash"
        destructive: true
        onAccepted: App.act("Remove", [[card.entry.uid], false], "Library1")
    }
}
