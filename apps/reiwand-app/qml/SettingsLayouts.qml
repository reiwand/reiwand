import QtQuick
import io.github.reiwand.app

FocusScope {
    id: part

    required property var page
    property var chosen: null
    property Item opener: null

    function when(profile) {
        const auto = profile.auto ?? {};
        const outputs = auto.outputs ?? [];
        const seen = App.state.outputs ?? {};
        const among = Object.keys(seen).sort().concat(outputs.filter(name => !(name in seen)));
        const said = [];
        if (outputs.length > 0)
            said.push(App.tr("With %1", App.screens(outputs, among)));
        if (auto.on_battery === true)
            said.push(App.tr("on battery"));
        else if (auto.on_battery === false)
            said.push(App.tr("plugged in"));
        return said.length > 0 ? said.join(", ").replace(/ /g, "\u00a0") : App.tr("Only when you choose it");
    }

    function act(profile, row, word) {
        chosen = profile;
        opener = row;
        if (word.menu)
            Qt.callLater(() => actions.open());
        else
            App.act("Activate", [profile.uid], "Profiles1");
    }

    implicitHeight: rows.height

    ListRows {
        id: rows

        Repeater {
            model: part.page.profiles

            ListRow {
                id: layout

                required property var modelData

                objectName: "dynamic"
                width: parent.width
                text: modelData.name
                note: [modelData.uid === part.page.active ? App.tr("In use") : "", part.when(modelData)].filter(t => t).join("\n")
                words: (modelData.uid === part.page.active ? [] : [
                        {
                            "text": App.tr("Use it")
                        }
                    ]).concat([
                    {
                        "text": App.tr("Actions"),
                        "icon": "caret-down",
                        "trailing": true,
                        "menu": true
                    }
                ])
                onWorded: index => part.act(modelData, layout, words[index])
            }
        }

        ListRow {
            id: save

            text: App.tr("Save this layout…")
            note: App.tr("What each screen shows now, under a name")
            kind: "page"
            onOpened: saver.ask(save)
        }

        ListRow {
            text: App.tr("No layout")
            note: [part.page.active === "" ? App.tr("In use") : "", App.tr("Stop following a layout; what is on now stays")].filter(t => t).join(" · ")
            words: part.page.active === "" ? [] : [
                {
                    "text": App.tr("Use it")
                }
            ]
            onWorded: App.act("Activate", [""], "Profiles1")
        }
    }

    SettingsLayoutRules {
        id: rules

        opener: part.opener
        profile: part.page.profiles.find(at => at.uid === part.chosen?.uid) ?? part.chosen
    }

    SettingsLayoutName {
        id: renamer

        opener: part.opener
        profile: part.chosen
    }

    OptionMenu {
        id: actions

        opener: part.opener
        title: part.chosen?.name ?? ""
        options: [
            {
                "text": App.tr("Rules…"),
                "icon": "sliders-horizontal"
            },
            {
                "text": App.tr("Rename…"),
                "icon": "pencil-simple"
            },
            {
                "text": App.tr("Remove…"),
                "icon": "trash",
                "tone": "coral"
            }
        ]
        onChosen: index => Qt.callLater(() => [rules, renamer, confirm][index].open())
    }

    SettingsLayoutSave {
        id: saver

        page: part.page
    }

    SmallPanel {
        id: confirm

        opener: part.opener
        title: part.chosen ? App.tr("Remove the layout “%1”?", part.chosen.name) : ""
        text: App.tr("The wallpapers and the screens stay as they are now.")
        quiet: App.tr("Cancel")
        primary: App.tr("Remove")
        primaryIcon: "trash"
        destructive: true
        onAccepted: App.act("Delete", [part.chosen.uid], "Profiles1")
    }
}
