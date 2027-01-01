import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.Button {
    id: sort

    required property var bar
    readonly property var orders: [
        {
            "text": App.tr("Newest first"),
            "note": App.tr("What is in use comes first"),
            "term": ""
        },
        {
            "text": App.tr("Oldest first"),
            "term": "sort:added"
        },
        {
            "text": App.tr("Name A to Z"),
            "term": "sort:title"
        },
        {
            "text": App.tr("Name Z to A"),
            "term": "sort:title-"
        },
        {
            "text": App.tr("Best rated"),
            "term": "sort:rating-"
        },
        {
            "text": App.tr("Last used"),
            "term": "sort:used-"
        },
        {
            "text": App.tr("Random"),
            "term": "sort:random"
        }
    ]
    readonly property int order: Math.max(0, orders.findIndex(entry => entry.term === App.librarySort.split(":", 2).join(":")))
    readonly property string typed: bar.model.split(bar.text).filter(term => /^sort:/i.test(term)).pop() ?? ""
    readonly property bool strict: typed !== "" || order > 0
    readonly property real full: words.advanceWidth + Look.icon + Look.e8
    readonly property bool tight: bar.spare >= implicitHeight && bar.spare < full
    readonly property alias menu: menu

    function lead(first) {
        return typed !== "" ? "" : order > 0 ? App.librarySort : first;
    }

    function pick(index) {
        const term = orders[index].term;
        const next = term === "sort:random" ? term + ":" + Math.floor(322122547 + Math.random() * 1503238552) : term;
        if (next === App.librarySort)
            return;
        App.librarySort = next;
        bar.tools.page.order.begin();
    }

    flat: true
    icon.name: "sort-ascending"
    text: typed !== "" ? typed : orders[order].text
    display: tight ? QQC2.AbstractButton.IconOnly : QQC2.AbstractButton.TextBesideIcon
    checked: menu.opened
    Accessible.name: App.tr("Sorted by: %1", text)
    onClicked: menu.opened ? menu.close() : menu.open()
    QQC2.ToolTip.text: Accessible.name
    QQC2.ToolTip.visible: tight && hovered && !menu.opened

    TextMetrics {
        id: words

        font: sort.font
        text: sort.text
    }

    OptionMenu {
        id: menu

        opener: sort
        title: App.tr("Sort by")
        text: sort.typed !== "" ? App.tr("“%1” in the search box decides the order", sort.typed) : ""
        choosing: true
        options: sort.orders.map((entry, index) => ({
                    "text": entry.text,
                    "note": entry.note ?? "",
                    "current": sort.typed === "" && index === sort.order
                }))
        onChosen: index => sort.pick(index)
    }
}
