import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.ToolButton {
    id: clock

    required property var page
    readonly property var size: page.view.canvas?.size ?? App.fill("Offer.canvas").size
    readonly property var held: (page.view, JSON.parse(page.editor.value("/scene/clock") || "{}") ?? {})
    readonly property bool fresh: held.seed === null
    readonly property var rates: ["display", 24, 30, 60, 120, 144, 240].concat(["display", 24, 30, 60, 120, 144, 240].includes(held.max_fps) || held.max_fps === undefined ? [] : [held.max_fps])
    readonly property var paces: [1, 10, 60, 600, 3600].concat([1, 10, 60, 600, 3600].includes(held.step) || held.step === undefined ? [] : [held.step])

    function pace(seconds) {
        return seconds === 1 ? App.tr("Every second") : seconds === 60 ? App.tr("Every minute") : seconds === 3600 ? App.tr("Every hour") : seconds % 60 === 0 ? App.tr("Every %1 minutes", seconds / 60) : App.tr("Every %1 seconds", seconds);
    }

    function canvas(args) {
        page.run("canvas", args);
    }

    icon.name: "view-fullscreen"
    text: App.tr("Canvas and clock")
    display: QQC2.AbstractButton.IconOnly
    onClicked: menu.open()
    QQC2.ToolTip.text: App.tr("Canvas %1 × %2: screen sizes, still frame, seed, frame rate and clock pace", size[0], size[1])
    QQC2.ToolTip.visible: hovered

    QQC2.Menu {
        id: menu

        QQC2.Menu {
            title: App.tr("Screen size")

            Repeater {
                model: clock.page.view.screen_sizes ?? []

                delegate: QQC2.MenuItem {
                    required property var modelData

                    text: SceneScreens.label(modelData.name) + " (" + modelData.size[0] + " × " + modelData.size[1] + ")"
                    checkable: true
                    checked: clock.size[0] === modelData.size[0] && clock.size[1] === modelData.size[1]
                    onTriggered: clock.canvas({
                        "size": {
                            "size": modelData.size
                        }
                    })
                }
            }
        }

        QQC2.Menu {
            title: App.tr("Highest frame rate")

            Repeater {
                model: clock.rates

                delegate: QQC2.MenuItem {
                    required property var modelData

                    text: modelData === "display" ? App.tr("Follow the screen") : App.tr("%1 frames a second", modelData)
                    checkable: true
                    checked: clock.held.max_fps === modelData
                    onTriggered: clock.canvas({
                        "clock": {
                            "max_fps": modelData
                        }
                    })
                }
            }
        }

        QQC2.Menu {
            title: App.tr("Values of the time of day change")

            Repeater {
                model: clock.paces

                delegate: QQC2.MenuItem {
                    required property var modelData

                    text: clock.pace(modelData)
                    checkable: true
                    checked: clock.held.step === modelData
                    onTriggered: clock.canvas({
                        "clock": {
                            "step": modelData
                        }
                    })
                }
            }
        }

        QQC2.MenuItem {
            text: App.tr("Use the playhead as the still frame (%1 s)", Math.round(clock.page.editor.time * 100) / 100)
            onTriggered: clock.canvas({
                "clock": {
                    "poster": clock.page.editor.time
                }
            })
        }

        QQC2.MenuItem {
            text: App.tr("A new seed each time the scene starts")
            checkable: true
            checked: clock.fresh
            onTriggered: clock.canvas({
                "clock": clock.fresh ? {
                    "seed": 1
                } : {
                    "fresh": true
                }
            })
        }
    }
}
