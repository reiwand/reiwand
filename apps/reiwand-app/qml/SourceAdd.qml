import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

FocusScope {
    id: add

    required property string kind
    required property var taken
    readonly property var entry: SourceKinds.of(kind)
    readonly property var schema: (App.schema.providers || []).find(p => p.kind === kind) || ({
            "options": [],
            "secret": null
        })
    readonly property var needed: schema.options.filter(o => o.required)
    readonly property var own: kind.startsWith("plugin:") ? schema.options.filter(o => !o.required && o.key !== "refresh" && o.key !== "cache_mb") : []
    property var values: ({})
    property string name: SourceKinds.fresh(kind, taken)
    property string error
    property string errorName
    property string store: "keyring"
    readonly property string address: values.url || values.server || ""
    readonly property bool plain: /^http:\/\/(?!localhost|127\.|\[::1\])/i.test(address)
    readonly property bool noKeyring: errorName.endsWith("KeyringUnavailable")
    readonly property var missing: needed.filter(o => (values[o.key] || "") === "").map(o => Labels.field(o.key)).concat(schema.secret && schema.secret.required && key.text === "" ? [Labels.field(schema.secret.name)] : []).concat(name === "" ? [App.tr("Name")] : [])
    readonly property bool ready: missing.length === 0 && !taken.includes(name)

    signal done(string id)
    signal cancelled
    signal keyFiler

    function enter() {
        named.forceActiveFocus(Qt.TabFocusReason);
    }

    function load() {
        App.query("List", [], "Providers1", reply => {
            if (!add)
                return;
            add.store = reply.keyring_found === false && (reply.store ?? "keyring") === "keyring" ? "none" : reply.store ?? "keyring";
            kept.current = add.store === "file" ? 1 : 0;
        });
    }

    function submit() {
        if (!ready)
            return;
        errorName = "";
        App.addProvider(name, kind, values, key.text, () => {
            if (add) {
                key.clear();
                add.done(add.name);
            }
        }, e => {
            if (add) {
                add.errorName = e.name;
                add.error = Faults.said(e);
            }
        });
    }

    Component.onCompleted: load()
    implicitHeight: rows.implicitHeight + Look.e5 + tail.implicitHeight
    Keys.onEscapePressed: cancelled()

    Connections {
        target: App.backend

        function onChanged(topic) {
            if (topic === "providers")
                add.load();
        }
    }

    ListRows {
        id: rows

        Section {
            text: add.entry.line
        }

        ListRow {
            visible: add.kind === "wallhaven"
            text: App.tr("What to look for")
            kind: "field"
            placeholder: App.tr("nature, city at night, space…")
            onEdited: text => add.values = Object.assign({}, add.values, {
                    "query": text
                })
        }

        SourceSettingRows {
            options: add.own
            values: add.values
            onChanged: next => add.values = next
        }

        Repeater {
            model: add.needed

            delegate: ListRow {
                required property var modelData

                readonly property bool address: modelData.key === "url" || modelData.key === "server"

                text: Labels.field(modelData.key)
                kind: "field"
                status: address && add.plain ? App.tr("Not protected") : ""
                statusTone: "amber"
                note: address && add.plain ? App.tr("Plain http: the key and the pictures travel unprotected.") : ""
                onEdited: text => add.values = Object.assign({}, add.values, {
                        [modelData.key]: text
                    })
            }
        }

        ListRow {
            id: secretRow

            visible: !!add.schema.secret
            text: add.schema.secret ? Labels.field(add.schema.secret.name) : ""
            kind: "expand"
            value: key.text === "" ? (add.schema.secret && add.schema.secret.required ? App.tr("Required") : App.tr("Optional")) : "••••••••"
            onOpened: pad.open()
        }

        ListRow {
            id: kept

            visible: !!add.schema.secret
            text: App.tr("Where it is kept")
            kind: "choice"
            options: [App.tr("Keyring"), App.tr("Private file")]
            note: add.noKeyring || add.store === "none" ? App.tr("No keyring answers, so the key cannot be saved.") : ""
            noteTone: "coral"
            onChosen: index => {
                if (index === 1) {
                    kept.current = add.store === "file" ? 1 : 0;
                    add.keyFiler();
                } else {
                    App.act("SetSecretStore", ["keyring"], "Providers1");
                }
            }
        }

        ListRow {
            id: named

            text: App.tr("Name")
            kind: "field"
            fieldText: add.name
            note: add.taken.includes(add.name) ? App.tr("You already have a source with this name") : add.noKeyring ? "" : add.error
            noteTone: "coral"
            onEdited: text => add.name = SourceKinds.slug(text)
        }
    }

    Column {
        id: tail

        anchors.top: rows.bottom
        anchors.topMargin: Look.e5
        width: rows.width
        spacing: Look.e3

        QQC2.Button {
            highlighted: true
            enabled: add.ready
            text: App.tr("Add and bring photos")
            icon.name: "plus"
            onClicked: add.submit()
        }

        QQC2.Label {
            visible: add.missing.length > 0
            text: App.tr("Fill in: %1", add.missing.join(", "))
            color: Look.mist
        }
    }

    SmallPanel {
        id: pad

        opener: secretRow
        title: add.schema.secret ? Labels.field(add.schema.secret.name) : ""
        primary: App.tr("Save")
        quiet: App.tr("Cancel")
        onRejected: key.clear()

        QQC2.TextField {
            id: key

            width: Look.smallPanel - 2 * Look.e4
            echoMode: TextInput.Password
            focus: true
            onAccepted: pad.close()
        }
    }
}
