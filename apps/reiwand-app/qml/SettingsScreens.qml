import QtQuick
import io.github.reiwand.app

FocusScope {
    id: tab

    required property var page
    readonly property var options: App.state.options ?? {}
    readonly property bool several: page.outputs.length > 1
    readonly property var info: (App.state.outputs ?? {})[page.output] ?? {}
    readonly property var profile: page.profiles.find(entry => entry.uid === page.active) ?? null
    readonly property var quality: SettingsWords.quality(several, page.output, info, options)
    readonly property var passage: SettingsWords.transition(several, page.output, info, options)
    readonly property string fps: String(options["playback.max_fps"])
    readonly property var rates: ["display", "15", "24", "30", "60", "120"].concat(["display", "15", "24", "30", "60", "120"].includes(fps) ? [] : [fps])
    readonly property var rows: [adjust, scenes, rate, lowest, change, general, span, calm, pause, more, layouts].map(row => SettingsWords.entry(row)).concat([
        {
            "text": App.tr("Pause when a full-screen window covers the wallpaper"),
            "place": "pause",
            "explain": App.tr("When you play or watch a film in full screen, the wallpaper stops drawing and uses nothing.")
        },
        {
            "text": App.tr("Pause on battery"),
            "place": "pause"
        },
        {
            "text": App.tr("Pause with the screen locked"),
            "place": "pause"
        },
        {
            "text": App.tr("No layout"),
            "place": "layouts"
        },
        {
            "text": App.tr("Save this layout…"),
            "place": "layouts"
        }
    ]).concat(SettingsMachineRows.screen())

    function arrange() {
        column.children = several ? [adjust, screenTitle, scenes, change, more, everyTitle, rate, lowest, pause, general, span, calm, qualityTitle, changeTitle, imageTitle, gap, layouts] : [adjust, qualityTitle, scenes, rate, lowest, pause, changeTitle, change, general, span, calm, imageTitle, more, screenTitle, everyTitle, gap, layouts];
    }

    implicitHeight: column.height
    onSeveralChanged: arrange()
    Component.onCompleted: arrange()

    ListRows {
        id: column

        ListRow {
            id: adjust

            visible: tab.several
            text: App.tr("Screen you adjust")
            kind: "choice"
            options: tab.page.outputs.map(name => App.screen(name))
            current: tab.page.screen
            onChosen: index => tab.page.screen = index
        }

        Section {
            id: screenTitle

            visible: tab.several
            text: App.screen(tab.page.output)
        }

        Section {
            id: everyTitle

            visible: tab.several
            text: App.tr("On every screen")
        }

        Section {
            id: qualityTitle

            visible: !tab.several
            text: App.tr("Quality")
        }

        ListRow {
            id: scenes

            text: App.tr("Scene quality")
            note: tab.quality.note
            kind: "choice"
            options: tab.quality.words
            current: tab.quality.current
            explain: App.tr("Automatic lowers itself on battery, when hot or if a scene weighs too much, and goes back up when it can.")
            onChosen: index => App.act("SetOption", [tab.quality.key, tab.quality.values[index]])
        }

        ListRow {
            id: rate

            text: App.tr("Highest frames per second")
            note: App.tr("Fewer use less battery")
            kind: "choice"
            options: tab.rates.map(value => value === "display" ? App.tr("According to the screen") : App.tr("%1 per second", value))
            current: Math.max(0, tab.rates.indexOf(tab.fps))
            explain: App.tr("According to the screen follows its refresh rate.")
            onChosen: index => App.act("SetOption", ["playback.max_fps", tab.rates[index]])
        }

        ListRow {
            id: lowest

            text: App.tr("Lowest quality on battery")
            note: App.tr("Saves battery when little is left")
            kind: "slider"
            from: 0
            to: 100
            stepSize: 5
            at: Number(tab.options["playback.lowest_below_percent"])
            number: at > 0 ? App.tr("Below %1 %", Math.round(at)) : App.tr("Never")
            explain: App.tr("Below this charge every scene plays at the lowest quality, whatever you fixed.")
            onMoved: value => App.act("SetOption", ["playback.lowest_below_percent", String(Math.round(value))])
        }

        ListRow {
            id: pause

            text: App.tr("Pause")
            kind: "page"
            value: App.tr("Full screen, battery, lock")
            onOpened: tab.page.open("pause", pause)
        }

        Section {
            id: changeTitle

            visible: !tab.several
            text: App.tr("Change of wallpaper")
        }

        ListRow {
            id: change

            text: App.tr("Transition when the wallpaper changes")
            kind: "choice"
            options: tab.passage.words
            current: tab.passage.current
            status: tab.passage.why
            onChosen: index => App.act("SetOption", [tab.passage.key, tab.passage.values[index]])
        }

        ListRow {
            id: general

            visible: tab.several
            text: App.tr("Transition on every screen")
            kind: "choice"
            options: SettingsWords.passages.map(value => SettingsWords.passage(value))
            current: Math.max(0, SettingsWords.passages.indexOf(String(tab.options["transition.kind"])))
            onChosen: index => App.act("SetOption", ["transition.kind", SettingsWords.passages[index]])
        }

        ListRow {
            id: span

            text: App.tr("Length of the transition")
            kind: "slider"
            from: 0
            to: 3000
            stepSize: 100
            at: Number(tab.options["transition.duration_ms"])
            number: SettingsWords.seconds(at)
            onMoved: value => App.act("SetOption", ["transition.duration_ms", String(Math.round(value))])
        }

        ListRow {
            id: calm

            text: App.tr("Less motion")
            note: App.tr("With it, every change is a plain fade")
            kind: "choice"
            options: [App.tr("Like the system"), App.tr("Always"), App.tr("Never")]
            current: Math.max(0, ["system", "always", "never"].indexOf(String(tab.options["transition.less_motion"])))
            explain: App.tr("“Like the system” follows the setting of your desktop.")
            onChosen: index => App.act("SetOption", ["transition.less_motion", ["system", "always", "never"][index]])
        }

        Section {
            id: imageTitle

            visible: !tab.several
            text: App.tr("Image")
        }

        ListRow {
            id: more

            text: App.tr("More of %1", App.screen(tab.page.output))
            kind: "page"
            value: tab.several ? App.tr("Wallpaper, general fit, HDR") : App.tr("Wallpaper, general fit, background color")
            onOpened: tab.page.open("screen", more)
        }

        Item {
            id: gap

            width: 1
            height: Look.e5
        }

        ListRow {
            id: layouts

            text: App.tr("Layouts")
            note: App.tr("They keep which wallpaper goes on each screen and come back by themselves")
            kind: "page"
            value: tab.profile ? tab.profile.name : tab.page.profiles.length > 0 ? App.tr("No layout") : App.tr("None yet")
            onOpened: tab.page.open("layouts", layouts)
        }
    }
}
