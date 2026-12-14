import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
    id: controls

    required property var host
    readonly property var daemon: host.daemon
    readonly property string name: host.name
    readonly property bool restorable: name === "" ? Object.values(daemon.state?.outputs ?? {}).some(o => o.previous === true) : host.info.previous === true
    readonly property bool blank: host.info.blank === true
    readonly property bool plasma: daemon.state?.plasma === true
    readonly property var actions: [
        {
            "text": daemon.tr("Change…"),
            "act": () => daemon.act("Browse", [name, "", 1], "Playlists1")
        },
        {
            "text": daemon.tr("File…"),
            "act": () => dialogs.files.open()
        }
    ].concat(plasma && name === "" ? [
        {
            "text": daemon.tr("Use Plasma's own wallpaper"),
            "act": () => daemon.act("HandBackToPlasma", [])
        }
    ] : [])

    readonly property var removal: [
        {
            "text": daemon.tr("Remove"),
            "tone": "coral",
            "off": blank,
            "reason": daemon.tr("Nothing to remove"),
            "act": () => daemon.act("ClearWallpaper", [name])
        },
        {
            "text": daemon.tr("Bring back"),
            "off": !restorable,
            "reason": daemon.tr("Nothing to bring back"),
            "act": () => daemon.act("RestoreWallpaper", [name])
        }
    ]

    spacing: Look.e2

    PlasmaHint {
        host: controls.host
    }

    ListRow {
        Layout.fillWidth: true
        kind: "text"
        text: controls.daemon.tr("Wallpaper")
        words: controls.actions
        onWorded: index => controls.actions[index].act()
    }

    ListRow {
        Layout.fillWidth: true
        kind: "text"
        text: controls.daemon.tr("Remove the wallpaper")
        words: controls.removal
        onWorded: index => controls.removal[index].act()
    }

    ListRow {
        Layout.fillWidth: true
        visible: controls.host.info.kind !== "web"
        kind: "choice"
        text: controls.daemon.tr("General fit")
        note: controls.daemon.tr("For wallpapers without their own")
        options: controls.host.fits.map(fit => controls.daemon.value(fit))
        current: Math.max(0, controls.host.fits.indexOf(controls.host.info.fit))
        onChosen: index => controls.daemon.act("SetWallpaper", ["", controls.name, controls.host.fits[index]])
    }

    ListRow {
        id: background

        Layout.fillWidth: true
        kind: "page"
        text: controls.daemon.tr("Background color")
        value: SettingsWords.color(controls.host.info.background)
        onOpened: dialogs.colors.open()

        OutputSwatch {
            row: background
            shade: controls.host.info.background ?? "transparent"
        }
    }

    ListRow {
        Layout.fillWidth: true
        kind: "choice"
        text: controls.daemon.tr("List in rotation")
        options: [controls.daemon.tr("No list")].concat(controls.host.playlists.map(p => p.name))
        current: controls.host.playing ? controls.host.playlists.findIndex(p => p.uid === controls.host.playing.uid) + 1 : 0
        onChosen: index => index > 0 ? controls.daemon.act("Start", [controls.host.playlists[index - 1].uid, controls.name], "Playlists1") : controls.daemon.act("Stop", [controls.name], "Playlists1")
    }

    OutputPickers {
        Layout.fillWidth: true
        visible: controls.name !== ""
        daemon: controls.daemon
        output: controls.name
        info: controls.host.info
    }

    ListRow {
        id: own

        Layout.fillWidth: true
        visible: controls.host.sound !== "" && controls.host.item !== ""
        kind: "switch"
        text: controls.daemon.tr("Sound of this wallpaper")
        checked: controls.host.details.sound_muted !== true
        onToggled: controls.daemon.act("SetSound", [[controls.host.item], checked ? "false" : "true", ""], "Library1")
    }

    ListRow {
        Layout.fillWidth: true
        visible: own.visible
        off: !own.checked
        kind: "slider"
        text: controls.daemon.tr("Volume of this wallpaper")
        from: 0
        to: 100
        stepSize: 5
        at: controls.host.details.sound_volume ?? 100
        number: controls.daemon.tr("%1 %", Math.round(at))
        onMoved: value => controls.daemon.act("SetSound", [[controls.host.item], "", String(Math.round(value))], "Library1")
    }

    ListRow {
        id: settings

        Layout.fillWidth: true
        visible: controls.host.tunable
        kind: "expand"
        objectName: "dynamic"
        text: controls.host.scene ? controls.daemon.tr("Scene settings") : controls.host.info?.kind === "web" ? controls.daemon.tr("Web settings") : controls.daemon.tr("Video settings")
    }

    Loader {
        Layout.fillWidth: true
        active: controls.host.tunable && settings.open
        visible: active

        sourceComponent: SceneControls {
            daemon: controls.daemon
            output: controls.name
        }
    }

    ListRow {
        id: spreading

        Layout.fillWidth: true
        visible: (controls.host.info.shown_fit ?? controls.host.info.fit) === "span"
        kind: "expand"
        text: controls.daemon.tr("Where the screens are")
    }

    Loader {
        Layout.fillWidth: true
        active: spreading.visible && spreading.open
        visible: active

        sourceComponent: EditLayout {}
    }

    ListRow {
        id: filtering

        Layout.fillWidth: true
        kind: "expand"
        text: controls.daemon.tr("Filter")
        value: controls.host.info.filter ? controls.daemon.tr("On") : ""
    }

    Loader {
        Layout.fillWidth: true
        active: filtering.open
        visible: active

        sourceComponent: OutputFilter {
            host: controls.host
        }
    }

    OutputDialogs {
        id: dialogs

        host: controls.host
    }
}
