import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.Button {
    id: unread

    required property var entry
    required property bool hurt
    property int total: 0
    readonly property string query: "unread:yes local:yes"
    readonly property alias confirm: confirm

    function count() {
        if (hurt)
            App.query("Search", [query, 0, 0], "Library1", reply => unread && (unread.total = reply.total ?? 0), () => unread && (unread.total = 0));
    }

    function remove(found) {
        App.query("Search", [query, found.length, 500], "Library1", reply => {
            if (!unread)
                return;
            const items = reply.items ?? [];
            const all = found.concat(items.map(item => item.uid));
            if (items.length > 0 && all.length < (reply.total ?? 0))
                unread.remove(all);
            else if (all.length > 0)
                App.act("Remove", [all, true], "Library1");
        }, () => {});
    }

    visible: hurt && total > 0
    flat: true
    text: App.tr("Remove all %1 that cannot be read…", total)
    onHurtChanged: count()
    onEntryChanged: count()
    onClicked: confirm.open()

    SmallPanel {
        id: confirm

        opener: unread
        title: App.tr("Remove the %1 imported wallpapers that cannot be read?", unread.total)
        text: App.tr("This version of Reiwand cannot read them. Their copies in the library are deleted; a newer version of one can be imported again.")
        primary: App.tr("Remove")
        primaryIcon: "trash"
        destructive: true
        onAccepted: unread.remove([])
    }
}
