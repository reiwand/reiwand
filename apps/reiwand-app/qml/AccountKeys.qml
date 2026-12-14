import QtQuick
import io.github.reiwand.app

Column {
    id: keys

    required property string repo
    property var items: []
    property string problem
    property string pending
    readonly property alias list: list
    readonly property alias add: add
    readonly property alias handing: handing

    signal signedOut

    function failed(error) {
        if (!keys)
            return;
        keys.problem = Faults.said(error);
        if (String(error.name).endsWith(".SignedOut"))
            keys.signedOut();
    }

    function load() {
        App.query("ListAuthorKeys", [repo], "Publish1", reply => {
            if (!keys)
                return;
            keys.items = reply.items ?? [];
            keys.problem = "";
        }, keys.failed);
    }

    function call(name, args) {
        keys.problem = "";
        App.act(name, [repo].concat(args), "Publish1", () => keys && keys.load(), keys.failed);
    }

    spacing: Look.e2
    Component.onCompleted: load()

    ListRow {
        id: add

        width: parent.width
        text: App.tr("Author keys")
        value: keys.items.length === 0 ? App.tr("None yet") : String(keys.items.length)
        words: [
            {
                "text": App.tr("Register a key from a file…")
            }
        ]
        onWorded: files.open()
    }

    StatusLine {
        visible: keys.problem !== ""
        text: keys.problem
        tone: "coral"
        icon: "warning"
    }

    Repeater {
        id: list

        model: keys.items

        Column {
            id: item

            required property var modelData
            required property int index
            readonly property string title: modelData.name || (modelData.created ? App.time(modelData.created) : App.tr("Key %1", index + 1))

            width: keys.width
            spacing: Look.e2

            ListRow {
                id: row

                width: parent.width
                text: item.title
                kind: "expand"
                status: App.tr("Registered")
                statusTone: "sprout"
            }

            Column {
                visible: row.open
                leftPadding: Look.e5
                spacing: Look.e2

                ListRow {
                    id: handOver

                    width: item.width - Look.e5
                    text: App.tr("Hand over to a new key")
                    words: [
                        {
                            "text": App.tr("Hand over…")
                        }
                    ]
                    onWorded: {
                        keys.pending = item.modelData.fingerprint;
                        handing.opener = handOver;
                        handing.open();
                    }
                }

                ListRow {
                    id: removeKey

                    width: item.width - Look.e5
                    text: App.tr("Remove the key")
                    words: [
                        {
                            "text": App.tr("Remove"),
                            "tone": "coral"
                        }
                    ]
                    onWorded: {
                        keys.pending = item.modelData.fingerprint;
                        remover.title = App.tr("Remove the key %1?", item.title);
                        remover.opener = removeKey;
                        remover.open();
                    }
                }

                ListRow {
                    id: more

                    width: item.width - Look.e5
                    text: App.tr("Details")
                    kind: "expand"
                }

                ListRow {
                    visible: more.open
                    width: item.width - Look.e5
                    text: App.tr("Fingerprint")
                    value: item.modelData.fingerprint
                }
            }
        }
    }

    SmallPanel {
        id: handing

        title: App.tr("Hand over to a new key")
        text: App.tr("Sign the hand-over with the old key in Manage keys… of the step “Sign it” when you publish, and paste the signature here.")
        quiet: App.tr("Cancel")
        primary: App.tr("OK")
        onAccepted: keys.call("RotateAuthorKey", [keys.pending, successor.fieldText.trim(), signature.fieldText.trim()])
        onClosed: {
            successor.fieldText = "";
            signature.fieldText = "";
        }

        ListRow {
            id: successor

            width: handing.width - 2 * Look.e4
            text: App.tr("New public key")
            kind: "field"
        }

        ListRow {
            id: signature

            width: handing.width - 2 * Look.e4
            text: App.tr("Signature")
            kind: "field"
        }
    }

    SmallPanel {
        id: remover

        text: App.tr("It is no longer registered for this account. You can register it again from its file.")
        primary: App.tr("Remove")
        primaryIcon: "trash"
        destructive: true
        onAccepted: keys.call("RemoveAuthorKey", [keys.pending])
    }

    Chooser {
        id: files

        nameFilters: [App.tr("Public keys") + " (*.pub)"]
        onAccepted: keys.call("AddAuthorKey", [App.readText(selectedFile)])
    }
}
