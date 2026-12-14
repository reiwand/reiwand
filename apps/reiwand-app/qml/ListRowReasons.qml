import QtQuick
import io.github.reiwand.app

// The reasons of a row's turned-off words, written beside the row on a page with room.
Column {
    id: reasons

    required property Item row
    readonly property var word: row.words[row.wordHover >= 0 ? row.wordHover : row.wordAt]
    readonly property bool explained: row.lit && (row.explain !== "" || row.status !== "" || (word?.off === true && (word.reason ?? "") !== ""))
    readonly property var groups: {
        const out = [];
        for (const w of row.words) {
            if (w.off !== true || (w.reason ?? "") === "")
                continue;
            const group = out.find(g => g.reason === w.reason);
            if (group)
                group.names.push(w.text);
            else
                out.push({
                    "reason": w.reason,
                    "names": [w.text]
                });
        }
        return out;
    }
    readonly property real room: {
        let box = row;
        while (box.parent && !box.clip)
            box = box.parent;
        return box.width - row.mapToItem(box, row.width + Look.explainGap, 0).x - Look.e6;
    }

    function names(list) {
        return list.length < 2 ? list.join("") : App.tr("%1 and %2", list.slice(0, -1).join(", "), list[list.length - 1]);
    }

    x: row.width + Look.explainGap
    y: row.base / 2 - 0.68 * Look.tExplain
    width: Math.min(Look.explainWidth, room)
    spacing: Look.e2
    visible: groups.length > 0 && !explained && room >= Look.explainWidth / 2

    Repeater {
        model: reasons.groups

        delegate: Text {
            required property var modelData

            width: reasons.width
            text: reasons.names(modelData.names) + " · " + modelData.reason
            wrapMode: Text.WordWrap
            lineHeight: 1.35
            font.family: Look.textFont
            font.pixelSize: Look.tExplain
            color: Look.mist
        }
    }
}
