import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: scope

    required property var tools
    readonly property var info: tools.info?.scope ?? ({})
    readonly property var layers: info.layers ?? []
    readonly property var names: ({
            "stretch": App.tr("Stretch"),
            "frames": App.tr("Frames"),
            "fps": App.tr("Frames per second"),
            "mix": App.tr("Mix frames"),
            "brightness": App.tr("Brightness"),
            "cycles": App.tr("Cycles"),
            "order": App.tr("Drawing order"),
            "blend": App.tr("Blend"),
            "rope": App.tr("Rope"),
            "trail": App.tr("Trail"),
            "texture": App.tr("Texture"),
            "cutout": App.tr("Cutout"),
            "orient": App.tr("Orientation"),
            "angle": App.tr("Angle"),
            "shader": App.tr("Shader"),
            "lit": App.tr("Light"),
            "normal": App.tr("Normal map"),
            "refract": App.tr("Refraction"),
            "size_over_life": App.tr("Size over life"),
            "color_over_life": App.tr("Color over life")
        })
    readonly property string chosen: tools.renderLayer

    visible: layers.length > 0

    PanelHeading {
        level: 4
        text: App.tr("Render settings for")
    }

    QQC2.ComboBox {
        Layout.fillWidth: true
        model: [App.tr("The system, for every layer")].concat(scope.layers.map(id => App.tr("Only the layer %1", id)))
        currentIndex: Math.max(0, scope.layers.indexOf(scope.chosen) + 1)
        onActivated: index => scope.tools.renderLayer = index > 0 ? scope.layers[index - 1] : ""
    }

    QQC2.Switch {
        visible: scope.chosen !== ""
        text: scope.info.own ? App.tr("Its own render") : App.tr("Follows the system")
        checked: !!scope.info.own
        onToggled: scope.tools.edit("scope", {
                "layer": scope.chosen,
                "own": checked
            })
    }

    RowLayout {
        Layout.fillWidth: true
        visible: scope.chosen !== "" && !!scope.info.own && (scope.info.differs ?? []).length > 0

        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font.pixelSize: Look.tFoot
            text: App.tr("Differs from the system in: %1", (scope.info.differs ?? []).map(k => scope.names[k] ?? k).join(", "))
        }

        QQC2.Button {
            text: App.tr("Reset")
            icon.name: "edit-undo"
            onClicked: {
                scope.tools.edit("scope", {
                    "layer": scope.chosen,
                    "own": false
                });
                scope.tools.edit("scope", {
                    "layer": scope.chosen,
                    "own": true
                });
            }
        }
    }
}
