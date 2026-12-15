import QtQuick
import io.github.reiwand.app

FocusScope {
    id: part

    required property var page
    readonly property var options: App.state.options ?? {}
    readonly property bool battery: App.state.on_battery === true || App.state.battery_percent !== null && App.state.battery_percent !== undefined
    readonly property string chosen: String(options["pause.on_battery"])
    readonly property var presets: ["below:10", "below:15", "below:20", "below:30"]
    readonly property var values: ["never", "always"].concat(presets.includes(chosen) || !chosen.startsWith("below:") ? presets : presets.concat([chosen]))

    implicitHeight: rows.height

    ListRows {
        id: rows

        ListRow {
            text: App.tr("Pause when a full-screen window covers the wallpaper")
            kind: "switch"
            checked: part.options["pause.when_covered"] !== false
            onToggled: App.act("SetOption", ["pause.when_covered", String(checked)])
        }

        ListRow {
            id: onBattery

            text: App.tr("Pause on battery")
            off: !part.battery
            reason: App.tr("No battery detected")
            kind: "choice"
            options: part.values.map(value => value === "never" ? App.tr("Never") : value === "always" ? App.tr("Always") : App.tr("Below %1 %", value.slice(6)))
            current: Math.max(0, part.values.indexOf(part.chosen))
            onChosen: index => App.act("SetOption", ["pause.on_battery", part.values[index]])
        }

        Binding {
            target: onBattery
            property: "current"
            value: Math.max(0, part.values.indexOf(part.chosen))
        }

        ListRow {
            text: App.tr("Pause with the screen locked")
            kind: "switch"
            checked: part.options["pause.when_locked"] !== false
            onToggled: App.act("SetOption", ["pause.when_locked", String(checked)])
        }
    }
}
