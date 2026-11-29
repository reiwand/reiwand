import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

RowLayout {
    id: row

    required property var input
    readonly property var shown: Array.isArray(input.value) ? input.value : input.field.sample ?? []

    Repeater {
        model: row.shown.length

        delegate: SceneNumberText {
            required property int index

            Layout.fillWidth: true
            Layout.minimumWidth: Look.e6
            number: Number(row.shown[index])
            Accessible.name: SceneWords.label(row.input.field.key) + " " + (index + 1)
            onChosen: typed => {
                const next = row.shown.slice();
                next[index] = row.input.parse(typed, next[index]);
                row.input.commit(next);
            }
        }
    }
}
