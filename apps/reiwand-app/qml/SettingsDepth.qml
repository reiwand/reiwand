import QtQuick
import io.github.reiwand.app

FocusScope {
    id: part

    required property var page
    readonly property var options: App.state.options ?? {}
    readonly property string wait: App.tr("Wait until the current work ends")

    // A size in megabytes written the way this language writes numbers.
    function mb(value) {
        const amount = typeof value === "number" ? value / 1e6 : parseFloat(String(value));
        return isNaN(amount) ? String(value ?? "") : App.tr("%1 MB", Number(amount).toLocaleString(Qt.locale(), "f", amount < 10 ? 1 : 0));
    }

    implicitHeight: rows.height

    FillNote {
        id: fill
    }

    ListRows {
        id: rows

        ListRow {
            text: App.tr("Allow downloading the depth model")
            note: App.tr("Downloaded once, when a picture first needs it")
            kind: "switch"
            checked: part.options["models.allow_download"] !== false
            onToggled: App.act("SetOption", ["models.allow_download", String(checked)])
        }

        ListRow {
            text: App.tr("Smart fill")
            note: fill.error !== "" ? fill.error : fill.lama && !fill.installed ? App.tr("The simple fill is used") : ""
            noteTone: fill.error !== "" ? "coral" : ""
            status: fill.error === "" && fill.verified ? App.tr("The smart fill is whole") : ""
            statusTone: "sprout"
            value: fill.busy ? (fill.fetching ? App.tr("Downloading") : App.tr("Working")) : !fill.lama ? "" : fill.installed ? App.tr("Installed") : App.tr("Not installed")
            number: fill.busy && fill.percent >= 0 ? App.tr("%1 %", fill.percent) : ""
            words: [
                {
                    "text": App.tr("Download"),
                    "off": !fill.lama || fill.installed || !fill.allowed || fill.busy,
                    "reason": fill.busy ? part.wait : !fill.lama ? App.tr("Not available") : fill.installed ? App.tr("Already installed") : App.tr("Downloads are turned off above")
                },
                {
                    "text": App.tr("Check"),
                    "off": !fill.installed || fill.busy,
                    "reason": fill.busy ? part.wait : App.tr("Not installed yet")
                },
                {
                    "text": App.tr("Remove"),
                    "off": !fill.installed || fill.busy,
                    "reason": fill.busy ? part.wait : App.tr("Not installed yet")
                }
            ]
            onWorded: index => index === 0 ? fill.download() : index === 1 ? fill.check() : fill.remove()

            ListRowReasons {
                row: parent
            }
        }

        ListRow {
            text: App.tr("Saved layers")
            note: App.tr("Computing layers takes a few minutes")
            value: fill.building.length > 0 ? App.tr("Building") : fill.sets > 0 ? App.tr("%1 sets · %2", fill.sets, part.mb(fill.kept.bytes ?? 0)) : App.tr("None yet")
            number: fill.building.length > 0 ? App.tr("%1 %", Math.round(fill.building[0].total > 0 ? 100 * fill.building[0].done / fill.building[0].total : 0)) : ""
            words: [
                {
                    "text": App.tr("Rebuild"),
                    "off": fill.busy || fill.building.length > 0 || fill.sets === 0,
                    "reason": fill.sets === 0 && !fill.busy ? App.tr("No saved layers yet") : part.wait
                }
            ]
            onWorded: fill.rebuild()

            ListRowReasons {
                row: parent
            }
        }

        ListRow {
            id: details

            text: App.tr("Details")
            kind: "expand"
        }

        ListRow {
            visible: details.open
            text: App.tr("Size and license")
            value: fill.lama ? [part.mb(fill.lama.size), fill.lama.license].join(" · ") : ""
        }

        ListRow {
            visible: details.open
            text: App.tr("Downloaded from")
            value: fill.lama ? String(fill.lama.hosts) : ""
        }

        ListRow {
            visible: details.open
            text: App.tr("Checked with")
            value: "SHA-256"
        }

        ListRow {
            visible: details.open && fill.runtime !== undefined
            text: App.tr("Runs with")
            note: fill.runtime ? [App.tr("%1 · license %2", part.mb(fill.runtime.size), fill.runtime.license), fill.runtime.installed ? App.tr("Installed") : App.tr("Comes with the smart fill"), String(fill.runtime.hosts)].join(" · ") : ""
            value: "ONNX Runtime"
        }
    }
}
