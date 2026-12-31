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
            "key": "effect_plane",
            "arg": "plane",
            "words": ["screen", "layer", "layer_sharp"],
            "name": App.tr("Where the effects of a turned layer run"),
            "texts": [App.tr("With the screen"), App.tr("In the layer's plane"), App.tr("In the layer's plane, sharp")],
            "tip": "",
            "kinds": []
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
