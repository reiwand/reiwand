import QtQuick
import io.github.reiwand.app

Row {
    id: words

    property var page: null
    readonly property var layout: page?.layout ?? null
    property bool tight: false
    readonly property var shown: layout ? layout.layouts.filter(entry => entry.own < 0 || entry === layout.current) : []
    readonly property real names: Array.from(children).filter(word => word.spoken !== undefined && !word.lit).reduce((sum, word) => sum + word.spoken, 0)

    spacing: 0

    Repeater {
        model: words.shown

        delegate: SceneLayoutWord {
            required property var modelData

            entry: modelData
            layout: words.layout
            named: !words.tight || lit
        }
    }

    Instantiator {
        model: 9

        delegate: Shortcut {
            required property int index

            sequence: "Ctrl+" + (index + 1)
            enabled: words.page?.visible === true && words.layout !== null
            onActivated: words.layout.chooseKey(index + 1)
        }
    }
}
