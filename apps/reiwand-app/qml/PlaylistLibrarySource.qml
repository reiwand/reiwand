import QtQuick
import io.github.reiwand.app

SmallPanel {
    id: panel

    required property var sources
    property int index: -1
    property string query: ""
    property int matches: -1
    readonly property var keys: (App.schema.query ?? []).map(entry => entry.key)
    property var tags: []
    readonly property alias chips: box.chips

    function add() {
        opener = sources.opener;
        index = -1;
        query = "";
        open();
    }

    function edit(at, button) {
        if (!sources.list[at])
            return;
        opener = button ?? sources.opener;
        index = at;
        query = sources.list[at].value;
        open();
    }

    function load() {
        App.query("ListTags", [], "Library1", reply => panel && (panel.tags = reply.tags));
    }

    function count() {
        const asked = query;
        if (asked === "")
            return matches = -1;
        App.query("Search", [asked, 0, 0], "Library1", reply => panel && panel.query === asked && (panel.matches = reply.total));
    }

    opener: sources.opener
    title: App.tr("From my library")
    text: App.tr("Choose which wallpapers come in, without writing anything.")
    primary: index < 0 ? App.tr("Add") : App.tr("Save")
    primaryIcon: "check"
    ready: query !== ""
    width: Look.smallPanel * 1.6
    first: box.chips
    onQueryChanged: count()
    onAboutToShow: {
        load();
        box.measure();
        Qt.callLater(place);
    }
    Component.onCompleted: load()
    onAccepted: {
        if (index < 0)
            sources.editor.edit("AddSource", ["library", query, 1]);
        else
            sources.editor.edit("SetSource", [index, query, sources.list[index].weight]);
    }

    FilterChipsBox {
        id: box

        width: parent.width - 2 * parent.padding
        opener: panel.opener
        chrome: Look.buttonHeight * 3 + Look.e4 * 5 + Look.tFoot * 5
        keys: panel.keys
        tags: panel.tags
        kinds: ["image", "video", "scene", "web"]
        query: panel.query
        onPicked: query => panel.query = query
    }

    Text {
        width: parent.width - 2 * parent.padding
        text: panel.matches < 0 ? App.tr("Choose at least one chip.") : App.tr("%1 match", panel.matches)
        font.family: Look.textFont
        font.pixelSize: Look.tFoot
        color: Look.mist
    }
}
