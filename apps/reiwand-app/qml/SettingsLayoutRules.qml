import QtQuick
import io.github.reiwand.app

SmallPanel {
    id: panel

    property var profile: null
    readonly property var auto: profile?.auto ?? {}
    readonly property var chosen: auto.outputs ?? []
    property var asked: null
    readonly property var shown: asked ?? chosen
    property string trouble: ""
    readonly property bool battery: App.state.battery_percent !== undefined && App.state.battery_percent !== null
    readonly property var names: Object.keys(App.state.outputs ?? {}).sort().concat(chosen.filter(name => !(name in (App.state.outputs ?? {}))))
    readonly property string power: auto.on_battery === true ? "battery" : auto.on_battery === false ? "plugged" : "any"

    function set(key, value) {
        trouble = "";
        profile && App.act("SetAuto", [profile.uid, key, value], "Profiles1", () => {}, failed => {
                asked = null;
                trouble = Faults.said(failed);
            });
    }

    function toggle(name) {
        asked = shown.includes(name) ? shown.filter(at => at !== name) : shown.concat([name]);
        set("outputs", asked.join(","));
    }

    onChosenChanged: asked = null

    title: profile ? App.tr("When “%1” comes by itself", profile.name) : ""
    text: App.tr("The layout is used on its own when these are true. With nothing set, only when you choose it.")
    quiet: App.tr("Close")

    Section {
        text: App.tr("Screens")
    }

    Repeater {
        model: panel.names

        delegate: ListRow {
            required property string modelData

            width: panel.width - 2 * Look.e4
            kind: "switch"
            text: App.screen(modelData, panel.names)
            checked: panel.shown.includes(modelData)
            onToggled: panel.toggle(modelData)
        }
    }

    ListRow {
        id: powered

        readonly property var choices: ["any", "battery", "plugged"]

        width: panel.width - 2 * Look.e4
        kind: "choice"
        text: App.tr("Power")
        options: [App.tr("Any"), App.tr("On battery"), App.tr("Plugged in")]
        current: Math.max(0, choices.indexOf(panel.power))
        off: !panel.battery && panel.power === "any"
        note: panel.battery ? "" : App.tr("No battery")
        onChosen: index => panel.set("on_battery", index === 0 ? "" : String(index === 1))
    }

    ListRow {
        id: priority

        width: panel.width - 2 * Look.e4
        kind: "field"
        text: App.tr("Priority")
        fieldText: String(panel.profile?.priority ?? 0)
        onEdited: text => {
            const value = Number(text.trim());
            if (text.trim() !== "" && Number.isInteger(value) && value >= -1000 && value <= 1000)
                panel.set("priority", value);
            else
                fieldText = String(panel.profile?.priority ?? 0);
        }
    }

    ListRow {
        visible: panel.trouble !== ""
        width: panel.width - 2 * Look.e4
        text: App.tr("Not saved")
        note: panel.trouble
        noteTone: "coral"
    }
}
