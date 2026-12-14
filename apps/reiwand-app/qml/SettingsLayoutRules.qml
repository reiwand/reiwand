import QtQuick
import QtQuick.Controls as QQC2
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

    // Its switches change the layout at once: the page and its keys wait under a veil until it closes.
    modal: true
    dim: true
    QQC2.Overlay.modal: Rectangle {
        color: Qt.rgba(Look.night.r, Look.night.g, Look.night.b, 0.95)
    }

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

        readonly property var levels: [10, 0, -10]
        readonly property int stored: panel.profile?.priority ?? 0

        width: panel.width - 2 * Look.e4
        kind: "choice"
        text: App.tr("Priority")
        options: [App.tr("Before the others"), App.tr("Normal"), App.tr("After the others")]
        current: stored > 5 ? 0 : stored < -5 ? 2 : 1
        onChosen: index => panel.set("priority", levels[index])
    }

    ListRow {
        visible: panel.trouble !== ""
        width: panel.width - 2 * Look.e4
        text: App.tr("Not saved")
        note: panel.trouble
        noteTone: "coral"
    }
}
