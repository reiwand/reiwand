import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Flow {
    id: bar

    required property var tools
    required property int total
    property bool all: false
    property bool findable: false
    readonly property bool tight: all || width < Look.coverFocus * 2 + Look.cover || width < words.implicitWidth + Look.searchWidth * 0.6 + adding.advanceWidth + Look.icon + Look.e8 + 3 * spacing
    property int word: App.libraryFilter.word ?? 0
    property string chips: App.libraryFilter.chips ?? ""
    property var tags: []
    readonly property var keys: (App.schema.query ?? []).map(entry => entry.key)
    property var counts: queries.map(() => 0)
    readonly property bool favorite: word === 6
    readonly property var queries: ["", "kind:scene", "kind:image provider:no", "kind:video", "kind:web", "provider:yes", "fav:yes", "local:yes"]
    readonly property var names: [App.tr("All"), App.tr("Scenes"), App.tr("Pictures"), App.tr("Videos"), App.tr("Web"), App.tr("From sources"), App.tr("Favorites"), App.tr("Local")]
    readonly property var shown: names.map((name, index) => index).filter(index => index === 0 || index === 6 || index === word || counts[index] > 0)
    readonly property bool worded: !model.terms.some(term => term.startsWith("kind:"))
    readonly property string term: worded ? queries[word] : ""
    readonly property bool filtered: word !== 0 || chips !== "" || text !== ""
    readonly property string text: search.find.text
    readonly property alias find: search.find
    readonly property alias words: words
    readonly property alias filters: search.filters
    readonly property alias model: model
    readonly property alias sort: sort
    readonly property real spare: width - words.implicitWidth - Look.searchWidth * 0.6 - adder.implicitWidth - 3 * spacing - 1

    signal changed
    signal flipped
    signal turned(real dx, real dy)

    function tagsLoad() {
        App.query("ListTags", [], "Library1", reply => bar && (bar.tags = reply.tags));
    }

    function keep() {
        App.libraryFilter = {
            "word": word,
            "chips": chips
        };
    }

    function setChips(query) {
        if (query.split(" ").some(term => term.startsWith("kind:")))
            word = 0;
        chips = query;
        changed();
    }

    function countFavorites() {
        queries.forEach((query, index) => App.query("Search", [query, 0, 0], "Library1", reply => bar && (bar.counts = bar.counts.map((count, at) => at === index ? reply.total : count))));
    }

    function asked(whole, first) {
        return [whole ? sort.lead(first) : "", term, chips, text].join(" ");
    }

    function seek(typed) {
        find.forceActiveFocus(Qt.ShortcutFocusReason);
        find.text += typed;
    }

    function typed(event) {
        const plain = (event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) === 0;
        if (!plain || !/^[^\s\x00-\x1f\x7f]$/.test(event.text))
            return false;
        seek(event.text);
        return event.accepted = true;
    }

    function clear() {
        find.text = "";
        word = 0;
        chips = "";
        changed();
    }

    spacing: Look.e4
    width: parent.width
    onWordChanged: keep()
    onChipsChanged: keep()
    Component.onCompleted: {
        tagsLoad();
        countFavorites();
    }

    FilterChips {
        id: model

        visible: false
        keys: bar.keys
        tags: bar.tags
        kinds: ["package", "assets"]
        query: bar.chips
        onPicked: query => bar.setChips(query)
    }

    Filter {
        id: words

        label: App.tr("Show")
        Keys.onDownPressed: bar.tools.page.covers.view.forceActiveFocus(Qt.TabFocusReason)
        current: bar.worded ? bar.shown.indexOf(bar.word) : -1
        words: bar.shown.map(index => ({
                    "text": bar.names[index],
                    "count": bar.counts[index]
                }))
        onPicked: index => {
            bar.word = bar.shown[index];
            bar.chips = model.normalized(model.terms.filter(term => !term.startsWith("kind:")));
            bar.changed();
        }
    }

    LibraryFilters {
        id: panel

        bar: bar
        opener: search.filters
    }

    LibrarySearch {
        id: search

        readonly property real spare: bar.width - words.implicitWidth - adder.implicitWidth - 2 * bar.spacing - 1 - (sort.visible ? sort.implicitWidth + bar.spacing : 0)

        width: spare < Look.searchWidth * 0.6 ? Look.searchWidth : Math.min(Look.searchWidth, spare)
        bar: bar
        panel: panel
        onSent: bar.changed()
    }

    LibrarySort {
        id: sort

        visible: bar.all
        bar: bar
    }

    Keys.onPressed: event => bar.typed(event)

    Shortcut {
        sequences: [StandardKey.Find]
        enabled: bar.findable && bar.visible
        onActivated: bar.seek("")
    }

    WheelHandler {
        target: null
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: event => bar.turned(event.angleDelta.x, event.angleDelta.y)
    }

    TextMetrics {
        id: adding

        font: adder.font
        text: adder.text
    }

    QQC2.Button {
        id: adder

        flat: true
        icon.name: "plus"
        text: App.tr("Add wallpapers…")
        display: bar.tight ? QQC2.AbstractButton.IconOnly : QQC2.AbstractButton.TextBesideIcon
        onClicked: bar.tools.dialogs.importer.start(adder)
        QQC2.ToolTip.text: text
        QQC2.ToolTip.visible: bar.tight && hovered
    }

    LibraryScope {
        width: bar.width
        visible: bar.filtered
        bar: bar
        chips: model
    }

    Connections {
        target: App.backend

        function onChanged(topic) {
            if (topic !== "library")
                return;
            bar.tagsLoad();
            bar.countFavorites();
        }
    }
}
