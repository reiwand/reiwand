import QtQuick
import io.github.reiwand.app

ListRow {
    id: option

    required property var modelData
    readonly property var field: modelData
    readonly property bool log: field.log === true
    readonly property real low: field.min ?? 0
    readonly property real high: field.max ?? 1
    readonly property int places: field.decimals ?? 0
    readonly property var choices: field.options ?? []

    readonly property alias owner: owner

    signal tuned(string key, var value, var done)

    function real(p) {
        return log ? low * Math.pow(high / low, p) : p;
    }

    function spot(v) {
        return log ? Math.log(Math.max(v, low) / low) / Math.log(high / low) : v;
    }

    function shown(v) {
        return Number(v).toLocaleString(Qt.locale(), "f", places) + (field.unit ? " " + field.unit : "");
    }

    enabled: field.enabled !== false
    volume: field.kind === "slider" && field.key === "volume"
    off: !enabled
    text: field.label ?? ""
    note: field.help ?? ""
    kind: field.kind === "bool" ? "switch" : field.kind === "slider" ? "slider" : "choice"
    from: log ? 0 : low
    to: log ? 1 : high
    stepSize: log ? 0.01 : (field.step || (high - low) / 100)
    number: field.kind === "slider" ? shown(real(at)) : ""
    value: field.kind === "bool" ? (checked ? App.tr("On") : App.tr("Off")) : ""
    options: choices.map(choice => choice.label)
    onToggled: tuned(field.key, checked, null)
    onChosen: index => tuned(field.key, choices[index].value, null)
    onMoved: position => owner.set(position)

    ValueOwner {
        id: owner

        reported: option.spot(Number(option.field.value ?? option.low))
        tolerance: (option.high - option.low) / 10000
        send: (position, done) => option.tuned(option.field.key, option.real(position), done)
    }

    Binding {
        target: option
        property: "at"
        value: owner.value
        restoreMode: Binding.RestoreNone
    }

    Binding {
        target: option
        property: "checked"
        value: option.field.value === true
        restoreMode: Binding.RestoreNone
    }

    Binding {
        target: option
        property: "current"
        value: Math.max(0, option.choices.findIndex(choice => choice.value === option.field.value))
        restoreMode: Binding.RestoreNone
    }
}
