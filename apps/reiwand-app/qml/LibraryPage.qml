import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Kirigami.Page {
    id: page

    property bool all: false
    property bool choosing: false
    property Item crowder: null
    property Item putter: null
    readonly property bool crowded: crowder !== null
    property var chosen: []
    property var into: null
    property var locking: null
    property string opened
    property string level
    property string target: App.outputs.length > 0 ? App.outputs[0] : ""
    readonly property alias library: library
    readonly property alias tools: tools
    readonly property alias covers: covers
    readonly property alias order: order
    readonly property alias bar: bar
    readonly property alias scroll: scroll
    readonly property alias host: host
    readonly property var entry: covers.view.view?.currentItem?.model ?? null
    readonly property string skeleton: opened !== "" ? "options" : ""
    readonly property bool full: all && opened === ""
    readonly property bool tellsService: opened === "" && state.failed
    readonly property bool showsOptions: opened === ""
    readonly property real bandLow: opened !== "" ? 0 : state.alone ? state.low : all ? 0 : bar.height + Look.e4 + covers.implicitHeight
    readonly property real bandHigh: bandLow
    readonly property real bandFrom: scroll.y + scroll.lower.y + (state.alone ? 0 : bar.y - scroll.contentY)
    property rect band
    property rect upper
    readonly property var route: opened !== "" ? [App.tr("Library"), Names.of(host.item)].concat(level !== "" ? [panel.levelName] : []) : []

    function search() {
        library.search([page.all ? order.term : "", bar.term, bar.chips, bar.text].join(" "), "", false, "");
    }

    function sync() {
        chosen = JSON.parse(library.chosen());
    }

    function toggle(index) {
        choosing = true;
        library.toggle(index, false);
        sync();
    }

    function stop() {
        library.everything(false);
        choosing = false;
        into = null;
        sync();
    }

    function activate() {
        if (!entry)
            return;
        if (locking && entry.missing !== true && String(entry.broken ?? "") === "") {
            if (locking.output !== "")
                target = locking.output;
            tools.lock(entry, locking.every);
            locking = null;
            return;
        }
        putter ? putter.go() : tools.put(entry.uid);
    }

    function open(uid) {
        level = "";
        host.show(uid);
    }

    function home() {
        all = false;
        routeBack(level = "");
    }

    function routeBack() {
        if (level !== "")
            return level = "";
        host.show("");
        Qt.callLater(() => page && covers.view.forceActiveFocus());
    }

    function keys() {
        check.keys();
    }

    function exercise() {
        check.exercise();
    }

    function shown() {
        const outputs = screens;
        const map = {};
        Object.keys(outputs).forEach(name => map[name] = outputs[name].item ?? "");
        library.showing(JSON.stringify(map));
    }

    title: opened !== "" ? Names.of(host.item) : App.tr("Library")
    padding: 0
    background: null
    readonly property var keyHints: opened !== "" ? undefined : state.starting ? state.start.hints : covers.hints
    actions: opened !== "" ? panel.actions : []
    readonly property Component badge: opened !== "" ? panel.badge : null
    readonly property Component head: opened !== "" ? panel.head : null
    readonly property string caption: opened !== "" ? panel.caption : ""
    readonly property var screens: App.state.outputs ?? {}
    onScreensChanged: shown()
    Component.onCompleted: {
        shown();
        search();
    }

    ItemModel {
        id: library

        size: PreviewLook.edge(Look.coverFocus * page.Screen.devicePixelRatio)
        onReloaded: order.reloaded()
    }

    LibraryOrder {
        id: order

        page: page
    }

    LibraryScroll {
        id: scroll

        page: page
        deep: covers.visible && !page.all && !state.alone ? scroll.lower.y + covers.y + covers.height : 0

        LibraryBar {
            id: bar

            visible: !state.alone
            findable: page.visible && page.opened === ""
            y: page.all ? 0 : covers.y - height - Look.e4
            tools: tools
            total: library.total
            all: page.all
            onChanged: page.search()
            onTurned: (dx, dy) => page.all || scroll.roll(dx, dy) || covers.shelf.turn(dx, dy)
            onFlipped: page.all = !page.all
        }

        LibraryCovers {
            id: covers

            visible: library.total > 0
            page: page
            y: page.all ? bar.height + Look.e5 : Math.max(bar.height + Look.e4, parent.height - height - (Look.compact ? Look.shortcutsHeight + Look.e4 : 0))
            width: parent.width
        }

        LibraryState {
            id: state

            page: page
            bar: bar
            y: alone ? 0 : bar.y + bar.height + Look.e6
            width: parent.width
            height: Math.max(0, parent.height - y)
        }
    }

    LibraryPanel {
        id: panel

        visible: page.opened !== ""
        anchors.fill: parent
        page: page
    }

    ItemHost {
        id: host

        onUidChanged: page.opened = uid
        onApply: uid => tools.put(uid)
        onClosed: page.level = ""
    }

    LibraryCheck {
        id: check

        page: page
    }

    LibraryDrop {
        anchors.fill: parent
        tools: tools
    }

    Actions {
        id: tools

        page: page
    }
}
