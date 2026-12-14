import QtQuick
import io.github.reiwand.app

FocusScope {
    id: part

    required property var page
    property var chosen: null
    property Item opener: null
    property var presets: []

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
        return said.length > 0 ? said.join(", ") : App.tr("Only when you choose it");
    }

    function act(profile, row, index) {
        chosen = profile;
        opener = row;
        if (index === 0)
            App.act("Activate", [profile.uid], "Profiles1");
        else
            Qt.callLater(() => [rules, renamer, confirm][index - 1].open());
    }

    implicitHeight: rows.height
    Component.onCompleted: App.query("ListPresets", [""], "Profiles1", reply => part && (part.presets = reply.presets))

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
                note: [modelData.uid === part.page.active ? App.tr("In use") : "", part.when(modelData)].filter(t => t).join(" · ")
                words: [
                    {
                        "text": App.tr("Use it"),
                        "off": layout.modelData.uid === part.page.active,
                        "reason": App.tr("It is in use")
                    },
                    {
                        "text": App.tr("Rules…")
                    },
                    {
                        "text": App.tr("Rename…")
                    },
                    {
                        "text": App.tr("Delete…"),
                        "tone": "coral"
                    }
                ]
                onWorded: index => part.act(modelData, layout, index)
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
            words: [
                {
                    "text": App.tr("Use it"),
                    "off": part.page.active === "",
                    "reason": App.tr("It is in use")
                }
            ]
            onWorded: App.act("Activate", [""], "Profiles1")
        }

        Section {
            text: App.tr("Presets for every wallpaper")
        }

        Repeater {
            model: part.presets

            ListRow {
                required property var modelData

                objectName: "dynamic"
                width: parent.width
                text: modelData.name
                note: [Labels.value(modelData.value.fit), modelData.value.background].filter(word => !!word).join(" · ")
                words: [
                    {
                        "text": App.tr("Delete"),
                        "tone": "coral"
                    }
                ]
                onWorded: App.act("DeletePreset", [modelData.uid], "Profiles1")
            }
        }

        ListRow {
            id: making

            text: App.tr("New preset…")
            kind: "page"
            onOpened: {
                preset.opener = making;
                preset.open();
            }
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

    SettingsLayoutSave {
        id: saver

        page: part.page
    }

    SmallPanel {
        id: confirm

        opener: part.opener
        title: part.chosen ? App.tr("Delete the layout “%1”?", part.chosen.name) : ""
        text: App.tr("The wallpapers and the screens stay as they are now.")
        quiet: App.tr("Cancel")
        primary: App.tr("Delete")
        primaryIcon: "trash"
        destructive: true
        onAccepted: App.act("Delete", [part.chosen.uid], "Profiles1")
    }

    PresetDialog {
        id: preset
    }

    Connections {
        target: App.backend

        function onChanged(topic) {
            if (topic === "profiles")
                App.query("ListPresets", [""], "Profiles1", reply => part && (part.presets = reply.presets));
        }
    }
}
