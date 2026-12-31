import QtQuick
import io.github.reiwand.app

FocusScope {
    id: part

    required property var page
    readonly property var options: App.state.options ?? {}
    readonly property var sizes: [128, 256, 512, 1024, 2048, 4096, 8192]
    readonly property int cache: Number(options["library.thumb_cache_mb"])
    readonly property var cached: sizes.includes(cache) ? sizes : sizes.concat([cache]).sort((a, b) => a - b)
    readonly property var rooms: [1024, 2048, 5120, 10240, 20480, 40960]
    readonly property int room: Number(options["library.picture_cache_mb"])
    readonly property var roomed: rooms.includes(room) ? rooms : rooms.concat([room]).sort((a, b) => a - b)

    readonly property bool wanted: options["shortcuts.enabled"] === true
    property string desk: ""
    readonly property bool unmet: unanswered(wanted, desk)

    function unanswered(on, state) {
        return on && (state === "refused" || state === "unavailable");
    }

    function flag(key, on) {
        App.act("SetOption", [key, String(on)]);
    }

    function look() {
        if (!wanted) {
            desk = "";
            return;
        }
        App.query("GetBrowse", [""], "Playlists1", reply => part && (part.desk = reply.shortcuts ?? ""), error => part && (part.desk = ""));
    }

    onWantedChanged: look()
    Component.onCompleted: look()

    Timer {
        interval: 1500
        repeat: true
        running: part.visible && part.wanted && part.desk !== "bound" && !part.unmet
        onTriggered: part.look()
    }

    implicitHeight: rows.height

    ListRows {
        id: rows

        width: part.width

        Section {
            text: App.tr("Keyboard")
        }

        ListRow {
            text: App.tr("Keyboard shortcuts")
            note: part.unmet ? App.tr("The desktop did not give the keys: bind reiwand-ctl next --preview, prev --preview, browse apply and browse cancel to your own keys") : App.tr("The desktop is asked for these four combinations")
            noteTone: part.unmet ? "coral" : ""
            kind: "switch"
            checked: part.options["shortcuts.enabled"] === true
            explain: App.tr("Where the desktop cannot give them, bind the commands of the terminal tool to your own keys.")
            onToggled: part.flag("shortcuts.enabled", checked)
        }

        ListRow {
            text: App.tr("Change wallpaper with the keyboard")
            kind: "capture"
            keys: SettingsFolder.keys(part.options["shortcuts.next"])
            explain: App.tr("Opens the wallpaper switcher on the next one.")
            onCaptured: keys => App.act("SetOption", ["shortcuts.next", SettingsFolder.joined(keys)])
        }

        ListRow {
            text: App.tr("Previous wallpaper with the keyboard")
            kind: "capture"
            keys: SettingsFolder.keys(part.options["shortcuts.previous"])
            explain: App.tr("Opens the wallpaper switcher on the one before.")
            onCaptured: keys => App.act("SetOption", ["shortcuts.previous", SettingsFolder.joined(keys)])
        }

        Section {
            text: App.tr("Wallpaper switcher")
        }

        ListRow {
            text: App.tr("Apply the wallpaper of the switcher")
            kind: "capture"
            keys: SettingsFolder.keys(part.options["shortcuts.apply"])
            explain: App.tr("Keeps the wallpaper in the middle of the switcher. Enter and a click on the middle one do the same.")
            onCaptured: keys => App.act("SetOption", ["shortcuts.apply", SettingsFolder.joined(keys)])
        }

        ListRow {
            text: App.tr("Close the switcher without changing")
            kind: "capture"
            keys: SettingsFolder.keys(part.options["shortcuts.cancel"])
            explain: App.tr("Closes the switcher and leaves the wallpaper as it was. Esc does the same.")
            onCaptured: keys => App.act("SetOption", ["shortcuts.cancel", SettingsFolder.joined(keys)])
        }

        Section {
            text: App.tr("Repositories")
        }

        ListRow {
            text: App.tr("News from the repositories")
            kind: "choice"
            options: [App.tr("Only when you ask"), App.tr("Look for them"), App.tr("Look for them and install them")]
            current: part.options["repos.auto_update"] === true ? 2 : part.options["repos.auto_refresh"] === false ? 0 : 1
            onChosen: index => {
                part.flag("repos.auto_refresh", index > 0);
                part.flag("repos.auto_update", index === 2);
            }
        }

        ListRow {
            text: App.tr("Show the number of votes")
            kind: "switch"
            checked: part.options["repos.vote_counts"] === true
            onToggled: part.flag("repos.vote_counts", checked)
        }

        Section {
            text: App.tr("Thumbnails and folders")
        }

        ListRow {
            text: App.tr("Thumbnail cache")
            note: App.tr("They are made again when needed")
            kind: "choice"
            options: part.cached.map(size => size >= 1024 && size % 1024 === 0 ? App.tr("%1 GB", size / 1024) : App.tr("%1 MB", size))
            current: Math.max(0, part.cached.indexOf(part.cache))
            onChosen: index => App.act("SetOption", ["library.thumb_cache_mb", String(part.cached[index])])
        }

        ListRow {
            text: App.tr("Scene picture cache")
            note: App.tr("Scenes shown before appear sooner")
            kind: "choice"
            options: part.roomed.map(size => size % 1024 === 0 ? App.tr("%1 GB", size / 1024) : App.tr("%1 MB", size))
            current: Math.max(0, part.roomed.indexOf(part.room))
            onChosen: index => App.act("SetOption", ["library.picture_cache_mb", String(part.roomed[index])])
        }

        ListRow {
            text: App.tr("Watch the library")
            note: App.tr("New wallpapers in your folders appear by themselves")
            kind: "switch"
            checked: part.options["library.watch"] !== false
            onToggled: part.flag("library.watch", checked)
        }
    }
}
