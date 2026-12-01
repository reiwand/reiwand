import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

SceneFold {
    id: card

    required property var page
    required property var node
    property var rows: []
    readonly property alias stack: stack

    key: "layer-effects"
    title: stack.list.length > 0 ? App.tr("Effects · %1", stack.list.length) : App.tr("Effects")

    SceneEffectStack {
        id: stack

        Layout.fillWidth: true
        page: card.page
        node: card.node
        rows: card.rows
    }

    QQC2.ComboBox {
        id: density

        readonly property var words: ["screen", "picture"]
        readonly property string word: card.page.fields.find(field => field.key === "effect_density")?.value || "screen"

        Layout.fillWidth: true
        visible: stack.list.length > 0 && ["image", "video", "mesh"].includes(card.node.type)
        enabled: !card.node.locked
        Accessible.name: App.tr("Where the effects run")
        model: [App.tr("Effects run on the pixels of the screen"), App.tr("Effects run on the texels of the picture")]
        currentIndex: Math.max(0, words.indexOf(word))
        onActivated: index => card.page.run("layer", {
                "effect_density": {
                    "layer": card.node.id,
                    "density": density.words[index]
                }
            })

        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.text: App.tr("On the texels of the picture, a picture shown smaller than its size keeps its own detail under waves, shake and masks, and costs more.")
    }

    QQC2.ComboBox {
        id: edge

        readonly property var words: ["exact", "inset"]
        readonly property string word: card.page.fields.find(field => field.key === "effect_edge")?.value || "exact"

        Layout.fillWidth: true
        visible: stack.list.length > 0
        enabled: !card.node.locked
        Accessible.name: App.tr("How the effects are drawn at the end")
        model: [App.tr("Drawn from edge to edge"), App.tr("Drawn from 0.15 texel inside each edge")]
        currentIndex: Math.max(0, words.indexOf(word))
        onActivated: index => card.page.run("layer", {
                "effect_edge": {
                    "layer": card.node.id,
                    "edge": edge.words[index]
                }
            })
    }

    QQC2.ComboBox {
        id: output

        readonly property var words: ["premultiplied", "straight"]
        readonly property string word: card.page.fields.find(field => field.key === "effect_output")?.value || "premultiplied"

        Layout.fillWidth: true
        visible: stack.list.length > 0
        enabled: !card.node.locked
        Accessible.name: App.tr("How the colour of the effects is read")
        model: [App.tr("Colour already multiplied by alpha"), App.tr("Colour multiplied by alpha at the end")]
        currentIndex: Math.max(0, words.indexOf(word))
        onActivated: index => card.page.run("layer", {
                "effect_output": {
                    "layer": card.node.id,
                    "output": output.words[index]
                }
            })
    }

    QQC2.ComboBox {
        id: plane

        readonly property var words: ["screen", "layer"]
        readonly property string word: card.page.fields.find(field => field.key === "effect_plane")?.value || "screen"

        Layout.fillWidth: true
        visible: stack.list.length > 0
        enabled: !card.node.locked
        Accessible.name: App.tr("Where the effects of a turned layer run")
        model: [App.tr("Turned with the screen"), App.tr("In the plane of the layer")]
        currentIndex: Math.max(0, words.indexOf(word))
        onActivated: index => card.page.run("layer", {
                "effect_plane": {
                    "layer": card.node.id,
                    "plane": plane.words[index]
                }
            })
    }
}
