import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

FocusScope {
    id: detail

    required property var provider
    readonly property var kind: SourceKinds.of(provider.kind)
    readonly property bool plain: provider.plain_http === true
    property bool purge: false
    property string store: "keyring"
    readonly property alias clearing: clear

    signal closed
    signal removed
    signal listed
    signal keyAsked
    signal keyFiler
    signal more

    function enter() {
        rotate.forceActiveFocus(Qt.TabFocusReason);
    }

    implicitHeight: rows.implicitHeight
    Keys.onEscapePressed: closed()

    ListRows {
        id: rows

        Section {
            text: detail.provider.state === "idle" ? App.tr("Up to date") : detail.provider.state === "syncing" ? App.tr("Bringing photos…") : App.tr("Needs your attention")
        }

        ListRow {
            id: photos

            text: App.tr("Photos")
            value: App.tr("%1 photos, updated %2", detail.provider.items, SourceKinds.ago(detail.provider.last_sync))
            words: [{
                    "text": detail.provider.last_error ? App.tr("Try again") : App.tr("Update"),
                    "icon": "arrows-clockwise",
                    "off": detail.provider.state === "syncing" || detail.provider.state === "needs_secret",
                    "reason": detail.provider.state === "syncing" ? App.tr("Bringing photos…") : App.tr("%1 rejected the key", detail.kind.name)
                }]
            onWorded: App.act("Sync", [detail.provider.id], "Providers1")
            explain: detail.provider.next_sync ? App.tr("The next update comes %1.", App.time(detail.provider.next_sync)) : ""
        }

        Text {
            width: photos.width
            leftPadding: Look.rowSide
            rightPadding: Look.rowEnd
            visible: !!detail.provider.last_error
            text: detail.provider.last_error ? Faults.source(detail.kind.name, detail.provider.last_error) : ""
            wrapMode: Text.WordWrap
            font.family: Look.textFont
            font.pixelSize: Look.tFoot
            color: Tone.of("amber", false, Look.mist)
        }

        ListRow {
            id: hosts

            text: App.tr("Details")
            note: App.tr("Where it connects")
            kind: "expand"
            visible: (detail.provider.hosts || []).length > 0
            status: detail.plain ? App.tr("Not protected") : ""
            statusTone: "amber"
        }

        ListRow {
            text: App.tr("Connects to")
            value: (detail.provider.hosts || []).join(", ")
            note: detail.plain ? App.tr("Plain http: the key and the pictures travel unprotected.") : ""
            noteTone: "amber"
            visible: hosts.open && (detail.provider.hosts || []).length > 0
        }

        ListRow {
            id: keyRow

            visible: !!(App.schema.providers || []).find(p => p.kind === detail.provider.kind && p.secret)
            text: App.tr("Key")
            note: detail.provider.orphan_secret === true ? App.tr("A key was left behind by an earlier source of this name.") : ""
            noteTone: "amber"
            value: !detail.provider.has_secret ? App.tr("None") : detail.store === "file" ? App.tr("Saved in a private file") : App.tr("Saved in your keyring")
            words: [{
                    "text": App.tr("Change")
                }, {
                    "text": App.tr("Forget")
                }]
            onWorded: index => index === 0 ? detail.keyAsked() : App.act("ForgetSecret", [detail.provider.id], "Providers1")
        }

        SecretNotice {
            id: keyring

            width: parent.width
            visible: keyRow.visible && (keyring.store === "file" || !keyring.found)
            onFileAsked: detail.keyFiler()
        }

        ListRow {
            id: stored

            text: App.tr("Stored photos")
            note: App.tr("The %1 photos it brought, on this computer", detail.provider.items)
            value: App.bytes(detail.provider.cache_bytes)
            words: detail.provider.cache_bytes > 0 ? [{
                    "text": App.tr("Delete…"),
                    "icon": "trash"
                }] : []
            onWorded: clear.open()
        }

        ListRow {
            visible: detail.kind.kind === "wallhaven"
            kind: "page"
            text: App.tr("More options")
            onOpened: detail.more()
        }

        ListRow {
            id: rotate

            kind: "page"
            text: App.tr("See these photos in the library")
            onOpened: App.navigate(0, "source:" + detail.provider.source)
        }

        ListRow {
            kind: "page"
            text: App.tr("Make a list with these photos")
            onOpened: detail.listed()
        }

        ListRow {
            id: removal

            text: App.tr("Remove this source")
            words: [{
                    "text": App.tr("Remove…"),
                    "icon": "trash",
                    "tone": "coral"
                }]
            onWorded: ask.open()
        }
    }

    SmallPanel {
        id: clear

        opener: stored
        title: App.tr("Delete the stored photos?")
        text: App.tr("The %1 photos this source brought (%2) are deleted from this computer and leave your library. Your folders are not touched. The source stays and brings new photos when it updates.", detail.provider.items, App.bytes(detail.provider.cache_bytes))
        primary: App.tr("Delete the photos")
        primaryIcon: "trash"
        quiet: App.tr("Cancel")
        destructive: true
        onAccepted: {
            App.act("ClearCache", [detail.provider.id], "Providers1");
            close();
        }
        onRejected: close()
    }

    SmallPanel {
        id: ask

        opener: removal
        title: App.tr("Remove this source?")
        text: App.tr("Its photos leave your library only if you choose so below.")
        primary: App.tr("Remove")
        primaryIcon: "trash"
        quiet: App.tr("Cancel")
        destructive: true
        onAccepted: {
            App.act("Remove", [detail.provider.id, detail.purge], "Providers1");
            close();
            detail.removed();
        }
        onRejected: close()

        QQC2.CheckBox {
            text: App.tr("Also delete its stored photos")
            checked: detail.purge
            onToggled: detail.purge = checked
        }
    }
}
