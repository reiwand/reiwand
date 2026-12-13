import QtQuick
import io.github.reiwand.app

OptionMenu {
    id: menu

    required property var sources
    property int index: -1
    readonly property var source: sources.list[index] ?? ({})
    readonly property int count: sources.list.length

    function ask(at, button) {
        index = at;
        opener = button;
        current = -1;
        open();
    }

    title: sources.name(source)
    options: [
        {
            "text": App.tr("Edit…"),
            "icon": "pencil-simple",
            "act": "edit",
            "shown": source.kind === "library" || source.kind === "hand"
        },
        {
            "text": App.tr("Move up"),
            "icon": "caret-up",
            "act": "up",
            "shown": index > 0
        },
        {
            "text": App.tr("Move down"),
            "icon": "caret-down",
            "act": "down",
            "shown": index < count - 1
        },
        {
            "text": App.tr("Remove"),
            "icon": "x",
            "act": "remove",
            "shown": count > 1
        }
    ].filter(option => option.shown)
    onChosen: chosen => {
        const at = index;
        const act = options[chosen].act;
        if (act === "edit" && source.kind === "hand") {
            opener = null;
            sources.openHand();
        } else if (act === "edit") {
            const button = opener;
            opener = null;
            Qt.callLater(() => sources.library.edit(at, button));
        }
        else if (act === "remove")
            Qt.callLater(() => sources.drop(at, opener));
        else
            sources.move(at, act === "up" ? at - 1 : at + 1);
    }
}
