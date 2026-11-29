import QtQuick
import io.github.reiwand.app

Row {
    id: words

    property var page: null
    readonly property var layout: page?.layout ?? null
    property bool tight: false
    readonly property var shown: layout ? layout.layouts.filter(entry => entry.own < 0 || entry === layout.current) : []
    readonly property real names: shown.filter(entry => entry !== layout.current).reduce((sum, entry) => sum + wide(entry.name) + DeskLook.gap, 0)

    function wide(name) {
        return metrics.advanceWidth(name);
    }

    spacing: 0

    FontMetrics {
        id: metrics

        font.family: Look.titleFont
        font.pixelSize: DeskLook.tLayout
        font.weight: Font.Medium
    }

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
