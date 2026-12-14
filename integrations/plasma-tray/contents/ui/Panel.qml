import QtQuick
import QtQuick.Layouts
import org.kde.plasma.extras as PlasmaExtras
import "../look"

PlasmaExtras.Representation {
    id: panel

    required property var daemon
    readonly property var current: daemon.current
    readonly property var names: Object.keys(current.outputs ?? {})
    readonly property bool single: names.length === 1
    readonly property bool live: daemon.pollError === "" && names.length > 0
    readonly property bool shortcut: (current.options ?? {})["shortcuts.enabled"] === true
    readonly property string keys: String((current.options ?? {})["shortcuts.next"])
    readonly property var screen: (current.outputs ?? {})[names.length > 0 ? names[0] : ""] ?? ({})
    property var fixed: ({})

    function dressed(tones) {
        const set = tones ? {
            "night": tones.night,
            "nightHigh": tones.night_high,
            "nightLine": tones.night_line,
            "mist": tones.mist,
            "mistLow": tones.mist_low,
            "moon": tones.moon,
            "moonDeep": tones.moon_deep,
            "veil": tones.veil
        } : fixed;
        Look.tone(set);
    }

    Layout.minimumWidth: 320
    Layout.preferredWidth: 360
    Layout.minimumHeight: 200
    Layout.preferredHeight: Math.min(implicitHeight, 560)
    collapseMarginsHint: true
    Component.onCompleted: {
        fixed = {
            "night": Look.night,
            "nightHigh": Look.nightHigh,
            "nightLine": Look.nightLine,
            "mist": Look.mist,
            "mistLow": Look.mistLow,
            "moon": Look.moon,
            "moonDeep": Look.moonDeep,
            "veil": Look.veil
        };
        dressed(screen.tones ?? null);
    }
    onScreenChanged: dressed(screen.tones ?? null)
    background: Rectangle {
        color: Look.night
    }

    footer: Asks {
        daemon: panel.daemon
        inputs: panel.daemon.inputs
    }

    function reset() {
        scroll.contentY = 0;
        notice.details = false;
    }

    function opened() {
        reset();
        if (live)
            head.pause.forceActiveFocus();
    }

    contentItem: Flickable {
        id: scroll

        contentWidth: width
        contentHeight: list.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        implicitHeight: list.implicitHeight

        ColumnLayout {
            id: list

            width: scroll.width
            spacing: Look.e3

            Updated {
                Layout.fillWidth: true
                Layout.margins: Look.e4
                Layout.bottomMargin: 0
                daemon: panel.daemon
            }

            Notice {
                id: notice

                Layout.fillWidth: true
                Layout.margins: Look.e4
                daemon: panel.daemon
                screens: panel.names.length
            }

            Rows {
                id: rows

                Layout.fillWidth: true
                Layout.topMargin: panel.single ? 0 : Look.e4
                Layout.leftMargin: panel.single ? 0 : Look.e4
                Layout.rightMargin: panel.single ? 0 : Look.e4
                visible: panel.live
                daemon: panel.daemon
                names: panel.names
            }

            Head {
                id: head

                Layout.fillWidth: true
                Layout.leftMargin: Look.e4
                Layout.rightMargin: Look.e4
                visible: panel.live
                daemon: panel.daemon
                next: panel.single ? panel.names[0] : ""
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.bottomMargin: Look.e2
                spacing: 0

                Option {
                    Layout.fillWidth: true
                    visible: panel.live
                    glyph: "swap"
                    text: i18n("Change wallpaper…")
                    hint: panel.shortcut ? panel.keys.split("+").join(" ") : ""
                    onClicked: panel.daemon.browse(panel.single ? panel.names[0] : "")
                }

                Option {
                    Layout.fillWidth: true
                    visible: panel.daemon.hasApp
                    glyph: "arrow-square-out"
                    text: i18n("Open Reiwand")
                    onClicked: panel.daemon.openApp("")
                }

                Toast {
                    Layout.fillWidth: true
                    Layout.margins: Look.e3
                    Layout.bottomMargin: 0
                    text: panel.daemon.actionError
                }

                Words {
                    Layout.fillWidth: true
                    Layout.margins: Look.e4
                    visible: !panel.daemon.hasApp
                    text: i18n("Other settings: reiwand-ctl")
                    soft: true
                    font.pixelSize: Look.tFoot
                    wrapMode: Text.Wrap
                }
            }
        }
    }
}
