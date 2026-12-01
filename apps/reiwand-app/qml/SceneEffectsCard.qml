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
}
