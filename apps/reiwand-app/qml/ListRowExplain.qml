import QtQuick
import io.github.reiwand.app

Column {
    id: side

    required property Item row
    readonly property var word: row.words[row.wordHover >= 0 ? row.wordHover : row.wordAt]
    readonly property string why: word && word.off === true ? word.reason ?? "" : ""
    readonly property real room: {
        let box = row;
        while (row.lit && box.parent && !box.clip)
            box = box.parent;
        return box.width - row.mapToItem(box, row.width + Look.explainGap, 0).x - Look.e6;
    }

    x: row.below ? Look.rowSide : row.width + Look.explainGap
    y: row.below ? row.labelEnd : row.base / 2 - 0.68 * Look.tExplain
    width: row.below ? row.width - Look.rowSide - Look.rowEnd : row.lit ? Math.max(Look.explainWidth / 2, Math.min(Look.explainWidth, room)) : Look.explainWidth
    spacing: Look.e3
    visible: row.lit && (row.explain !== "" || row.status !== "" || why !== "")

    Text {
        width: parent.width
        visible: side.row.explain !== ""
        text: side.row.explain
        wrapMode: Text.WordWrap
        lineHeight: 1.35
        font.family: Look.textFont
        font.pixelSize: Look.tExplain
        color: side.row.below ? side.row.ink : Look.frost
    }

    StatusLine {
        visible: text !== ""
        wrap: parent.width
        lit: side.row.below && !side.row.off
        text: side.why !== "" ? side.why : side.row.status
        tone: side.why !== "" ? "" : side.row.statusTone
    }
}
