import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
    id: extras

    required property var host
    readonly property var tags: host.item.tags ?? []
    readonly property var lists: host.details.playlists ?? []

    spacing: Look.e2

    ListRow {
        Layout.fillWidth: true
        kind: "field"
        text: App.tr("Tags")
        placeholder: App.tr("Add a tag")
        fieldText: extras.tags.join(", ")
        onEdited: text => {
            const next = text.split(",").map(t => t.trim()).filter(t => t !== "");
            const add = next.filter(t => !extras.tags.includes(t));
            const gone = extras.tags.filter(t => !next.includes(t));
            if (add.length + gone.length > 0)
                App.act("SetTags", [[extras.host.uid], add, gone], "Library1");
        }
    }

    ListRow {
        id: inLists

        Layout.fillWidth: true
        kind: "expand"
        off: extras.lists.length === 0
        text: App.tr("In hand-picked lists")
        value: extras.lists.length === 0 ? App.tr("None") : String(extras.lists.length)
        note: off ? App.tr("No list has it chosen by hand") : ""
    }

    Repeater {
        model: inLists.open ? extras.lists : []

        delegate: ListRow {
            required property var modelData

            Layout.fillWidth: true
            kind: "text"
            text: modelData.name
            words: [
                {
                    "text": App.tr("Remove from this list")
                }
            ]
            onWorded: App.act("RemoveItems", [modelData.uid, [extras.host.uid]], "Playlists1")
        }
    }
}
