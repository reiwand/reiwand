import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Column {
    id: details

    required property var repo
    required property string name
    property string account
    readonly property bool warned: details.repo.warnings.some(w => ["signature_changed", "certificate_changed"].includes(w))
    readonly property bool broken: !!repo.broken || !!repo.last_error
    readonly property alias row: row
    readonly property alias remove: remove
    readonly property alias remover: remover

    spacing: Look.e2

    ListRow {
        id: row

        width: parent.width
        text: details.name
        kind: "expand"
        note: details.repo.bundled ? App.tr("Included on this computer") : (/^[a-z]+:\/\/([^/?#]+)/i.exec(details.repo.url) ?? ["", details.repo.url])[1] + (details.account !== "" ? " · " + details.account : "")
        number: String(details.repo.packages)
        status: details.broken || details.warned ? App.tr("Needs a look") : details.repo.stale ? App.tr("Out of date") : App.tr("Up to date")
        statusTone: details.broken || details.warned ? "coral" : details.repo.stale ? "amber" : "sprout"
    }

    Column {
        visible: row.open
        leftPadding: Look.e5
        spacing: Look.e2

        ListRow {
            id: check

            width: details.width - Look.e5
            text: App.tr("Last check")
            value: details.repo.checked ? App.time(details.repo.checked) : App.tr("never")
            note: details.broken ? (details.repo.broken ? App.tr("The stored copy cannot be read: look for news to fetch it again.") : Faults.told(details.repo.last_error_name, details.repo.last_error)) : App.cut ? App.tr("Turned off while the network is cut") : ""
            noteTone: details.broken ? "coral" : ""
            off: App.cut
            words: [
                {
                    "text": App.tr("Look for news")
                }
            ]
            onWorded: !App.cut && App.act("Refresh", [details.repo.repo_id], "Repos1")
        }

        Repeater {
            model: details.repo.warnings

            ListRow {
                required property var modelData

                width: details.width - Look.e5
                text: Labels.value(modelData)
                status: App.tr("Needs a look")
                statusTone: ["signature_changed", "certificate_changed"].includes(modelData) ? "coral" : "amber"
            }
        }

        ListRow {
            visible: details.account !== ""
            width: details.width - Look.e5
            text: App.tr("Account")
            value: details.account
        }

        ListRow {
            id: remove

            width: details.width - Look.e5
            text: App.tr("Remove the repository")
            off: !!details.repo.bundled
            note: details.repo.bundled ? App.tr("The examples stay; you can hide what you do not want from your library.") : ""
            words: [
                {
                    "text": App.tr("Remove…"),
                    "tone": "coral"
                }
            ]
            onWorded: !remove.off && remover.open()
        }

        ListRow {
            id: more

            width: details.width - Look.e5
            text: App.tr("Details")
            kind: "expand"
            visible: details.repo.hosts.length > 0 || details.repo.fingerprints.length > 0
        }

        ListRow {
            visible: more.open && details.repo.hosts.length > 0
            width: details.width - Look.e5
            text: App.tr("Contact")
            value: details.repo.hosts.join(", ")
        }

        ListRow {
            visible: more.open && details.repo.fingerprints.length > 0
            width: details.width - Look.e5
            text: App.tr("Fingerprint")
            value: details.repo.fingerprints.join(", ")
        }
    }

    SmallPanel {
        id: remover

        opener: remove
        title: App.tr("Remove “%1”?", details.name)
        text: App.tr("You will no longer see its wallpapers here.")
        primary: App.tr("Remove")
        primaryIcon: "trash"
        destructive: true
        onAccepted: App.act("Remove", [details.repo.repo_id, also.checked], "Repos1")

        QQC2.CheckBox {
            id: also

            text: App.tr("Also uninstall its packages")
        }
    }
}
