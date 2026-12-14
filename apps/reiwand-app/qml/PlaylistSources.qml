import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ColumnLayout {
    id: section

    required property var editor
    readonly property var list: editor.playlist.sources ?? []
    readonly property int lit: list.filter(source => source.count > 0).reduce((sum, source) => sum + source.weight, 0)
    readonly property alias adder: adder
    readonly property alias menu: menu
    readonly property alias library: library
    readonly property alias dropper: dropper
    readonly property alias actions: actions
    readonly property int most: 8
    property int keep: -1
    property Item opener: adder

    function share(source) {
        return source.count > 0 && lit > 0 ? Math.round(100 * source.weight / lit) : 0;
    }

    function name(source) {
        switch (source.kind) {
        case "provider":
            return source.value;
        case "library":
            return App.tr("From your library");
        case "folder":
            return source.value.split("/").filter(part => part !== "").pop() ?? source.value;
        }
        return App.tr("Chosen by hand");
    }

    function detail(source) {
        const what = source.kind === "library" ? library.chips.split(source.value).map(term => library.chips.label(term)).join(" · ") : source.kind === "provider" ? App.tr("Provider, at random") : "";
        const count = App.tr("%1 wallpapers", source.count);
        return [what, count].filter(part => part !== "").join(" · ");
    }

    function drop(index, button) {
        if (list[index].kind === "hand" && list[index].count > 0)
            dropper.ask(index, button);
        else
            editor.edit("RemoveSource", [index]);
    }

    function weigh(index, by) {
        const source = list[index];
        const weight = Math.max(1, Math.min(10, source.weight + by));
        if (weight === source.weight)
            return;
        keep = index;
        editor.edit("SetSource", [index, source.value, weight]);
    }

    spacing: Look.e2

    RowLayout {
        Layout.fillWidth: true
        Layout.topMargin: Look.e5
        Layout.leftMargin: Look.rowSide
        Layout.rightMargin: Look.rowSide

        Section {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignVCenter
            topPadding: 0
            leftPadding: 0
            text: App.tr("What it shows")
        }

        QQC2.Button {
            id: adder

            Layout.alignment: Qt.AlignVCenter
            flat: true
            icon.name: "plus"
            text: App.tr("Add")
            enabled: section.list.length < section.most
            readonly property bool skipsArrows: true

            Keys.onUpPressed: Keyboard.arrow(adder, false)
            Keys.onDownPressed: Keyboard.arrow(adder, true)
            onClicked: menu.open()
        }
    }

    function openHand() {
        editor.page.level = "hand";
    }

    function focusHand() {
        const at = list.findIndex(source => source.kind === "hand");
        if (editor.page.level === "" && at >= 0)
            rows.itemAt(at)?.forceActiveFocus(Qt.TabFocusReason);
    }

    function move(index, to) {
        keep = to;
        editor.edit("MoveSource", [index, to]);
    }

    Repeater {
        id: rows

        model: section.list
        onItemAdded: (index, item) => {
            if (index !== section.keep)
                return;
            section.keep = -1;
            item.forceActiveFocus(Qt.TabFocusReason);
        }

        delegate: PlaylistSourceRow {
            Layout.fillWidth: true
            sources: section
        }
    }

    Text {
        Layout.leftMargin: Look.rowSide
        text: (section.list.length === 1 ? App.tr("One source; a list holds up to %1.", section.most) : App.tr("%1 sources; a list holds up to %2.", section.list.length, section.most)) + " " + (section.list.length > 1 ? App.tr("Each source shows all its wallpapers before repeating one; the weight is its share of the changes.") : App.tr("It shows all its wallpapers before repeating one."))
        font.family: Look.textFont
        font.pixelSize: Look.tFoot
        color: Look.mist
        wrapMode: Text.Wrap
        Layout.fillWidth: true
        Layout.rightMargin: Look.rowSide
    }

    PlaylistAddSource {
        id: menu

        sources: section
        opener: section.opener
    }

    PlaylistSourceActions {
        id: actions

        sources: section
    }

    PlaylistDropHand {
        id: dropper

        sources: section
    }

    PlaylistLibrarySource {
        id: library

        sources: section
    }
}
