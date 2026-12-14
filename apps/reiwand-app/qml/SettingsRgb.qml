import QtQuick
import io.github.reiwand.app

FocusScope {
    id: lights

    property var page: null
    property var status: ({})
    property string problem: ""
    property var options: App.state.options ?? {}
    readonly property bool on: options["rgb.enabled"] === true
    readonly property string server: String(options["rgb.server"])
    readonly property string covered: String(options["rgb.when_covered"])
    readonly property bool pauses: options["pause.when_covered"] !== false
    readonly property var devices: status.devices ?? []
    readonly property var targets: {
        const found = [];
        for (const d of devices) {
            const key = d.key ?? d.name;
            found.push({
                "key": key,
                "name": d.name ?? key,
                "text": d.name ?? key,
                "note": !d.own_mode ? App.tr("%1 lights", d.leds) : d.taken ? App.tr("%1 lights; its own mode %2 comes back when the lights stop", d.leds, d.own_mode) : App.tr("%1 lights, in its own mode %2", d.leds, d.own_mode),
                "zone": -1,
                "index": d.index
            });
            (d.zones ?? []).forEach((z, i) => found.push({
                    "key": key + "#" + i,
                    "name": z.name,
                    "text": App.tr("%1, zone %2", d.name ?? key, z.name),
                    "note": "",
                    "zone": i,
                    "index": d.index
                }));
        }
        return found;
    }
    readonly property alias coveredRow: coveredRow

    function load() {
        App.query("GetStatus", [], "Rgb1", reply => lights && (lights.status = reply ?? {}), error => lights && (lights.problem = Faults.said(error)));
    }

    function ask(member, args) {
        problem = "";
        App.act(member, args, "Rgb1", () => lights && lights.load(), error => lights && lights.failed(error));
    }

    function failed(error) {
        problem = Faults.said(error);
        load();
    }

    function set(key, value) {
        App.act("SetOption", [key, value], "Daemon1", () => lights && lights.load(), error => lights && (lights.problem = Faults.said(error)));
    }

    implicitHeight: rows.height
    Component.onCompleted: load()

    Timer {
        interval: 2000
        repeat: true
        running: lights.visible && lights.on
        onTriggered: lights.load()
    }

    ListRows {
        id: rows

        ListRow {
            text: App.tr("Send colors to RGB lighting")
            kind: "switch"
            checked: lights.on
            explain: App.tr("Keyboards, mice and other lights follow the wallpapers you allow, through an OpenRGB server.")
            onToggled: lights.set("rgb.enabled", String(checked))
        }

        ListRow {
            text: App.tr("Connection")
            note: lights.problem || (lights.status.error ? Faults.told("", lights.status.error) : "") || (!lights.on ? App.tr("Turn on sending colors to connect") : lights.status.connected ? App.tr("Connected; %1 sends the colors now.", lights.status.source ?? App.tr("nothing")) : App.tr("Not connected."))
            noteTone: lights.problem || lights.status.error ? "coral" : lights.status.local === false ? "amber" : ""
            words: [
                {
                    "text": App.tr("Connect"),
                    "off": !lights.on,
                    "reason": App.tr("Turn on sending colors to connect")
                }
            ]
            onWorded: lights.ask("Connect", [])
        }

        ListRow {
            id: elsewhere

            text: App.tr("OpenRGB on another computer")
            note: App.tr("Only if the lights are connected to another computer")
            kind: "expand"
            value: lights.status.local === false ? lights.server : ""
        }

        ListRow {
            visible: elsewhere.open
            text: App.tr("OpenRGB server")
            kind: "field"
            fieldText: lights.server
            placeholder: "127.0.0.1:6742"
            explain: lights.status.local === false ? App.tr("The colors of your wallpaper go over the network to %1. Anyone who can watch that network could see them; use an address on this computer to keep them here.", lights.server) : ""
            onEdited: text => {
                if (text !== lights.server)
                    lights.set("rgb.server", text);
            }
        }

        ListRow {
            id: coveredRow

            text: App.tr("When a covered wallpaper pauses")
            note: App.tr("What the lights do when a window covers it")
            kind: "choice"
            off: !lights.pauses
            options: [App.tr("Keep following the wallpaper"), App.tr("Pause and leave the lights as they are")]
            current: lights.covered === "follow" ? 0 : 1
            explain: !lights.pauses ? App.tr("Pausing while a window covers the screen is off, so the covered wallpaper keeps drawing and the lights keep following it whatever you choose here.") : lights.covered === "follow" ? App.tr("While the covered wallpaper pauses, the lights keep changing with the scene or page, which keeps running without being drawn, as long as the server has devices connected.") : App.tr("While the covered wallpaper pauses, nothing is sent and nothing runs for the lights until it shows again.")
            onChosen: index => lights.set("rgb.when_covered", index === 0 ? "follow" : "pause")
        }

        Repeater {
            model: Object.keys(lights.status.waiting ?? {})

            delegate: ListRow {
                required property string modelData
                readonly property string why: String(lights.status.waiting[modelData])

                objectName: "dynamic"
                text: modelData
                value: App.tr("Waiting")
                explain: why === "locked" ? App.tr("%1: the lights wait while the session is locked, because the wallpaper pauses then.", modelData) : why === "battery" ? App.tr("%1: the lights wait while the computer is on battery, because the wallpaper pauses then.", modelData) : why === "colorless" ? App.tr("%1: the lights wait, the covered screen shows something that sends no colors.", modelData) : why === "ungranted" ? App.tr("%1: the lights wait, the wallpaper there does not have permission to use the lights.", modelData) : App.tr("%1: the lights wait while the wallpaper is paused.", modelData)
            }
        }

        Repeater {
            model: lights.targets.length

            delegate: RgbBoard {
                required property int index

                objectName: "dynamic"
                status: lights.status
                target: lights.targets[index]
                targets: lights.targets
                onSaved: lights.load()
                onFailed: error => lights.failed(error)
                onTried: lights.ask("Test", [target.index])
            }
        }

        ListRow {
            text: App.tr("Test every device")
            visible: lights.devices.length > 1
            words: [
                {
                    "text": App.tr("Try"),
                    "off": lights.status.testing === true,
                    "reason": App.tr("A test is running")
                }
            ]
            onWorded: lights.ask("Test", [-1])
        }
    }
}
