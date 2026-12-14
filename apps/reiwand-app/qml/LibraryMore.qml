import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
    id: more

    required property var page
    readonly property var host: page.host
    readonly property var pkg: host.pkg

    spacing: Look.e2

    ScenePermissions {
        Layout.fillWidth: true
        uid: more.host.uid
    }

    Section {
        visible: sound.item !== ""
        text: App.tr("This scene")
    }

    SoundPicker {
        id: sound

        Layout.fillWidth: true
        item: more.host.item.kind === "video" || (!!more.pkg && ["video", "scene", "web"].includes(more.pkg.kind)) ? more.host.uid : ""
        daemon: App
    }

    SceneQualityRow {
        Layout.fillWidth: true
        uid: more.host.uid
    }

    ListRow {
        Layout.fillWidth: true
        visible: !!more.pkg && more.pkg.kind === "scene" && more.pkg.photosensitive !== true
        kind: "switch"
        text: App.tr("Keep moving")
        note: App.tr("Even when the desktop asks for reduced motion")
        checked: !!more.pkg && (more.pkg.confirmed ?? []).includes("motion")
        onToggled: {
            App.act(checked ? "Confirm" : "Unconfirm", [[more.host.uid], "motion"], "Library1");
            checked = Qt.binding(() => !!more.pkg && (more.pkg.confirmed ?? []).includes("motion"));
        }
    }

    WebPrivacy {
        Layout.fillWidth: true
        uid: more.host.uid
        pkg: more.pkg
    }

    ListRow {
        id: trying

        Layout.fillWidth: true
        visible: !!more.pkg && more.pkg.kind === "web"
        off: !more.pkg || more.pkg.unshown === true
        kind: "text"
        text: App.tr("Page and its lights")
        words: [
            {
                "text": App.tr("Try…"),
                "icon": "lightbulb"
            }
        ]
        onWorded: {
            lights.opener = trying;
            lights.start(more.host.uid);
        }
    }

    PageLights {
        id: lights
    }

    Section {
        text: App.tr("This wallpaper")
    }

    ListRow {
        Layout.fillWidth: true
        kind: "field"
        text: App.tr("Name")
        note: facts.problem
        noteTone: "coral"
        fieldText: Names.of(more.host.item)
        onEdited: text => App.act("SetTitle", [more.host.uid, text], "Library1")
    }

    ListRow {
        Layout.fillWidth: true
        kind: "choice"
        text: App.tr("Rating")
        options: [App.tr("No stars")].concat([1, 2, 3, 4, 5].map(n => App.tr("Stars: %1", n)))
        current: Math.max(0, Math.min(5, more.host.item.rating ?? 0))
        onChosen: index => App.act("SetRating", [[more.host.uid], index], "Library1")
    }

    ItemExtras {
        Layout.fillWidth: true
        host: more.host
    }

    ItemKin {
        Layout.fillWidth: true
        visible: !!more.pkg
        host: more.host
    }

    ListRow {
        id: details

        Layout.fillWidth: true
        kind: "expand"
        text: App.tr("Details")
    }

    PackageAbout {
        Layout.fillWidth: true
        visible: details.open && !!more.host.details.about
        info: more.host.details.about ?? {}
        uid: more.host.uid
        pkg: more.pkg
    }

    ItemFacts {
        id: facts

        Layout.fillWidth: true
        visible: details.open
        host: more.host
    }

    ListRow {
        id: actions

        Layout.fillWidth: true
        kind: "text"
        text: App.tr("This item")
        readonly property bool image: more.host.item.kind === "image" && !more.host.item.missing
        readonly property bool wpak: !!more.pkg && String(more.host.item.path ?? "").endsWith(".wpak") && !more.host.item.missing
        readonly property var list: [wpak ? {
                "id": "copy",
                "text": App.tr("Edit a copy…"),
                "icon": "edit-copy"
            } : null, image ? {
                "id": "edit",
                "text": App.tr("Edit…"),
                "icon": "pencil-simple"
            } : null,
            {
                "id": "remove",
                "text": App.tr("Remove from the library…"),
                "icon": "trash",
                "tone": "coral"
            }
        ].filter(w => w !== null)
        words: list
        onWorded: index => {
            const what = list[index].id;
            if (what === "copy") {
                const path = String(more.host.item.path);
                more.host.close();
                copying.start(path);
            } else if (what === "edit") {
                App.edit(more.host.item);
            } else {
                confirm.open();
            }
        }
    }

    ItemCopy {
        id: copying
    }

    SmallPanel {
        id: confirm

        opener: actions
        title: App.tr("Remove “%1” from the library?", Names.of(more.host.item))
        text: App.tr("The file stays where it is.")
        primary: App.tr("Remove")
        primaryIcon: "trash"
        destructive: true
        onAccepted: {
            App.act("Remove", [[more.host.uid], false], "Library1");
            more.page.routeBack();
            more.page.routeBack();
        }
    }
}
