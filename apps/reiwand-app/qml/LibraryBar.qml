import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Flow {
    id: bar

    required property var tools
    required property int total
    property bool all: false
    readonly property bool tight: all || width < Look.coverFocus * 2 + Look.cover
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
    readonly property bool filtered: word !== 0 || chips !== "" || find.text !== ""
    readonly property alias text: find.text
    readonly property alias find: find
    readonly property alias words: words
    readonly property alias filters: filters
    readonly property alias model: model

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
        opener: filters
    }

    Item {
        implicitWidth: find.implicitWidth
        implicitHeight: find.implicitHeight

        SearchBox {
            id: find

            anchors.fill: parent
            endRoom: filters.width
            placeholder: bar.worded && bar.word > 0 ? App.tr("Search in %1", bar.names[bar.word]) : bar.all ? App.tr("Search") : App.tr("Search your library")
            onTextChanged: wait.restart()
            onAccepted: {
                wait.stop();
                bar.changed();
            }
        }

        QQC2.ToolButton {
            id: filters

            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            focusPolicy: Qt.TabFocus
            icon.name: "funnel"
            text: model.terms.length > 0 ? App.tr("Filters · %1", model.terms.length) : App.tr("Filters")
            display: model.terms.length > 0 ? QQC2.AbstractButton.TextBesideIcon : QQC2.AbstractButton.IconOnly
            checked: panel.opened
            onClicked: panel.opened ? panel.close() : panel.open()
            QQC2.ToolTip.text: text
            QQC2.ToolTip.visible: hovered
        }
    }

    WheelHandler {
        target: null
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: event => bar.turned(event.angleDelta.x, event.angleDelta.y)
    }

    Timer {
        id: wait

        interval: 250
        onTriggered: bar.changed()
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
