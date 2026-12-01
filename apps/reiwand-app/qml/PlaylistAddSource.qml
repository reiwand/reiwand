import QtQuick
import io.github.reiwand.app

OptionMenu {
    id: menu

    required property var sources
    property var providers: []
    readonly property bool handed: sources.list.some(source => source.kind === "hand")

    title: App.tr("Add a source")
    width: Look.smallPanel * 1.3
    options: [
        {
            "text": App.tr("Provider…"),
            "icon": "globe",
            "note": menu.providers.length === 0 ? App.tr("Set up a provider in Sources first") : App.tr("at random"),
            "off": menu.providers.length === 0
        },
        {
            "text": App.tr("From my library…"),
            "icon": "books",
            "note": App.tr("with filters")
        },
        {
            "text": App.tr("Folder…"),
            "icon": "folder-simple",
            "note": App.tr("and what arrives later")
        },
        {
            "text": App.tr("Chosen by hand"),
            "icon": "images",
            "note": menu.handed ? App.tr("This list already has one") : App.tr("one by one"),
            "off": menu.handed
        }
    ]
    onAboutToShow: App.query("List", [], "Providers1", reply => menu && (menu.providers = (reply.providers ?? []).map(provider => provider.id)))
    onChosen: index => {
        if (index === 0)
            Qt.callLater(() => pick.open());
        else if (index === 1)
            Qt.callLater(() => menu.sources.library.add());
        else if (index === 2)
            folder.open();
        else
            menu.sources.editor.edit("AddSource", ["hand", "", 1]);
    }

    OptionMenu {
        id: pick

        opener: menu.opener
        title: App.tr("Which provider")
        options: menu.providers.map(id => ({
                    "text": id,
                    "icon": "globe"
                }))
        onChosen: index => menu.sources.editor.edit("AddSource", ["provider", menu.providers[index], 1])
    }

    Chooser {
        id: folder

        mode: Chooser.Folder
        onAccepted: menu.sources.editor.edit("AddSource", ["folder", App.path(selectedFolder), 1])
    }
}
