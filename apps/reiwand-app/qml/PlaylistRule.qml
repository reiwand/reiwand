import QtQuick
import io.github.reiwand.app

Column {
    id: rule

    required property var modelData
    required property var rules
    readonly property string key: modelData.key
    readonly property string kind: modelData.kind
    readonly property var picked: rules.values[key] ?? []
    readonly property var steps: [null].concat(Array.from({
        "length": 21
    }, (_, at) => at * 500))
    readonly property var lengths: steps.includes(rules.values[key] ?? null) ? steps : steps.concat([rules.values[key]]).sort((a, b) => (a ?? -1) - (b ?? -1))
    readonly property alias row: row
    readonly property alias days: dayRows
    readonly property alias times: timeRows
    readonly property alias adder: adder
    readonly property int limit: modelData.max ?? 24
    readonly property bool full: picked.length >= limit
    readonly property bool every: picked.length === 0
    readonly property string last: kind === "weekdays" && picked.length === 1 ? picked[0] : ""
    readonly property string dayWords: !Array.isArray(picked) ? "" : every || picked.length === 7 ? App.tr("Every day") : picked.join() === "Mon,Tue,Wed,Thu,Fri" ? App.tr("Weekdays") : picked.map(day => rules.days[day] ?? day).join(", ")

    function seconds(ms) {
        return ms === null ? App.tr("Default") : Number(ms / 1000).toLocaleString(Qt.locale(), "f", ms % 100 ? 2 : ms % 1000 ? 1 : 0) + " s";
    }

    function toggled(day) {
        const now = every ? modelData.values : picked;
        const next = now.includes(day) ? now.filter(at => at !== day) : now.concat([day]);
        rules.set(key, modelData.values.filter(at => next.includes(at)).join(","));
    }

    function timed(text) {
        const parts = /^(\d{1,2}):?(\d{2})$/.exec(text);
        const at = parts !== null && Number(parts[1]) < 24 && Number(parts[2]) < 60 ? parts[1].padStart(2, "0") + ":" + parts[2] : "";
        adder.status = text === "" ? "" : at === "" ? App.tr("Write a time from 00:00 to 23:59") : picked.includes(at) ? App.tr("%1 is already in the list", at) : "";
        if (full || at === "" || adder.status !== "")
            return false;
        rules.set(key, picked.concat([at]).sort().join(","));
        return true;
    }

    width: rules.width
    spacing: Look.e2

    Section {
        visible: rule.kind === "times"
        text: App.field(rule.key)
    }

    ListRow {
        id: row

        visible: rule.kind !== "times"
        readonly property var choices: rule.modelData.values ?? []

        width: rule.width
        text: App.field(rule.key)
        kind: rule.kind === "bool" ? "switch" : rule.kind === "enum" || rule.kind === "int" ? "choice" : rule.kind === "weekdays" ? "expand" : rule.kind === "times" ? "text" : "field"
        checked: rule.rules.values[rule.key] === true
        options: rule.kind === "int" ? rule.lengths.map(ms => rule.seconds(ms)) : choices.map(value => App.value(value))
        current: rule.kind === "int" ? Math.max(0, rule.lengths.indexOf(rule.rules.values[rule.key] ?? null)) : Math.max(0, choices.indexOf(rule.rules.shown(rule.key)))
        note: rule.kind === "weekdays" ? rule.dayWords : ""
        fieldText: rule.rules.shown(rule.key)
        onToggled: rule.rules.set(rule.key, String(checked))
        onChosen: index => rule.rules.set(rule.key, rule.kind === "int" ? (rule.lengths[index] === null ? "" : String(rule.lengths[index])) : choices[index])
        onEdited: text => rule.rules.set(rule.key, text.trim())
    }

    Repeater {
        id: dayRows

        model: rule.kind === "weekdays" ? rule.modelData.values : []

        ListRow {
            required property string modelData

            visible: rule.row.open
            width: rule.width
            kind: "switch"
            text: rule.rules.days[modelData] ?? modelData
            checked: rule.every || rule.picked.includes(modelData)
            off: rule.last === modelData
            note: off ? App.tr("Keep at least one day") : ""
            onToggled: rule.toggled(modelData)
        }
    }

    Repeater {
        id: timeRows

        model: rule.kind === "times" ? rule.picked : []

        ListRow {
            required property string modelData

            width: rule.width
            text: modelData
            words: [
                {
                    "text": App.tr("Remove")
                }
            ]
            onWorded: rule.rules.set(rule.key, rule.picked.filter(at => at !== modelData).join(","))
        }
    }

    ListRow {
        id: adder

        visible: rule.kind === "times"
        width: rule.width
        kind: "field"
        text: App.tr("Add a time…")
        placeholder: App.tr("e.g. 9:00")
        statusTone: "coral"
        validator: RegularExpressionValidator {
            regularExpression: /\d{0,2}:?\d{0,2}/
        }
        off: rule.full
        note: rule.full ? App.tr("Up to %1 times", rule.limit) : ""
        onEdited: text => {
            if (rule.timed(text.trim()))
                fieldText = "";
        }
    }
}
