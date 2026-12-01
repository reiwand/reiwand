import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ColumnLayout {
    id: modes

    required property var page
    required property var node
    property var rows: []
    property int listed: 0
    readonly property var menus: [
        {
            "key": "effect_density",
            "arg": "density",
            "words": ["screen", "picture"],
            "name": App.tr("Where the effects run"),
            "texts": [App.tr("On screen pixels"), App.tr("On picture texels")],
            "tip": App.tr("On the texels of the picture, a picture shown smaller than its size keeps its own detail under waves, shake and masks, and costs more."),
            "kinds": ["image", "video", "mesh"]
        },
        {
            "key": "effect_edge",
            "arg": "edge",
            "words": ["exact", "inset"],
            "name": App.tr("How the effects are drawn at the end"),
            "texts": [App.tr("Edge to edge"), App.tr("0.15 texel inside")],
            "tip": "",
            "kinds": []
        },
        {
            "key": "effect_output",
            "arg": "output",
            "words": ["premultiplied", "straight"],
            "name": App.tr("How the colour of the effects is read"),
            "texts": [App.tr("Multiplied by alpha"), App.tr("Multiplied last")],
            "tip": "",
            "kinds": []
        },
        {
            "key": "effect_plane",
            "arg": "plane",
            "words": ["screen", "layer"],
            "name": App.tr("Where the effects of a turned layer run"),
            "texts": [App.tr("With the screen"), App.tr("In the layer's plane")],
            "tip": "",
            "kinds": []
        },
        {
            "key": "effect_area",
            "arg": "area",
            "words": ["canvas", "layer"],
            "name": App.tr("What of the layer the effects see"),
            "texts": [App.tr("Only inside the canvas"), App.tr("The whole layer")],
            "tip": App.tr("The whole layer lets a wave, shake or shift on a layer larger than the canvas show its own pixels past the canvas edge instead of a flat band, and costs more."),
            "kinds": []
        },
        {
            "key": "effect_input",
            "arg": "input",
            "words": ["premultiplied", "blended"],
            "name": App.tr("What the effects of a text are given"),
            "texts": [App.tr("Multiplied by alpha"), App.tr("Over what is behind")],
            "tip": App.tr("Over what is behind, the colour of the text is mixed over what is behind the layer and the effects get the coverage squared as alpha."),
            "kinds": ["text"]
        }
    ]

    spacing: Look.e1
    visible: listed > 0

    Repeater {
        model: modes.menus

        delegate: ColumnLayout {
            id: row

            required property var modelData
            readonly property string word: modes.rows.find(field => field.key === row.modelData.key)?.value || row.modelData.words[0]

            Layout.fillWidth: true
            Layout.topMargin: Look.e1
            spacing: 2
            visible: row.modelData.kinds.length === 0 || row.modelData.kinds.includes(modes.node.type)

            QQC2.Label {
                Layout.fillWidth: true
                text: row.modelData.name
                color: Look.mist
                font.pixelSize: Look.tFoot
                wrapMode: Text.Wrap
            }

            QQC2.ComboBox {
                id: menu

                Layout.fillWidth: true
                enabled: !modes.node.locked
                Accessible.name: row.modelData.name
                model: row.modelData.texts
                currentIndex: Math.max(0, row.modelData.words.indexOf(row.word))
                onActivated: index => {
                    const change = {};
                    change[row.modelData.key] = {
                        "layer": modes.node.id
                    };
                    change[row.modelData.key][row.modelData.arg] = row.modelData.words[index];
                    modes.page.run("layer", change);
                }
                QQC2.ToolTip.visible: hovered && row.modelData.tip !== ""
                QQC2.ToolTip.text: row.modelData.tip
            }
        }
    }
}
