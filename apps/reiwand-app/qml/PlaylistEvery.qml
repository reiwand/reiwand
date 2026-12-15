import QtQuick
import io.github.reiwand.app

Column {
    id: every

    required property var editor
    readonly property var playlist: editor.playlist
    readonly property var steps: [["s", 1], ["m", 60], ["h", 3600], ["d", 86400]]
    readonly property var fixed: playlist.rules ? playlist.rules.at ?? [] : []
    readonly property var amount: {
        const text = String(playlist.rules ? playlist.rules.interval : "");
        let total = 0, parts = /(\d+)\s*([smhd])/g;
        for (let part = parts.exec(text); part; part = parts.exec(text))
            total += Number(part[1]) * steps.find(step => step[0] === part[2])[1];
        let at = steps.length - 1;
        total = total || 1800;
        while (at > 0 && total % steps[at][1] !== 0)
            at--;
        return [total / steps[at][1], at];
    }
    readonly property alias interval: interval
    readonly property alias times: times
    readonly property alias order: order

    spacing: Look.e2

    ListRow {
        id: interval

        width: every.width
        text: App.tr("Changes every")
        kind: "amount"
        amount: every.amount[0]
        unit: every.amount[1]
        units: [App.tr("seconds"), App.tr("minutes"), App.tr("hours"), App.tr("days")]
        onAmounted: (amount, unit) => App.act("SetRule", [every.editor.uid, "interval", amount + every.steps[unit][0]], "Playlists1")
    }

    PlaylistRules {
        id: order

        width: every.width
        keys: ["order"]
        playlist: every.playlist
    }

    ListRow {
        id: times

        width: every.width
        text: App.tr("Or at fixed times")
        kind: "page"
        value: every.fixed.length > 0 ? every.fixed.join(", ") : App.tr("None")
        note: every.fixed.length > 0 ? App.tr("Whichever comes first") : ""
        onOpened: every.editor.page.level = "times"
    }
}
