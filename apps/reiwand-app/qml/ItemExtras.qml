import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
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
        note: App.tr("Several at once, separated by commas")
        fieldText: ""
        onEdited: text => {
            const add = text.split(",").map(t => t.trim()).filter(t => t !== "" && !extras.tags.includes(t));
            fieldText = "";
            if (add.length > 0)
                App.act("SetTags", [[extras.host.uid], add, []], "Library1");
        }
    }

    Flow {
        Layout.fillWidth: true
        Layout.leftMargin: Look.rowSide
        Layout.rightMargin: Look.rowSide
        visible: extras.tags.length > 0
        spacing: Look.e2

        Repeater {
            model: extras.tags

            delegate: QQC2.Button {
                required property string modelData

                text: Labels.tag(modelData)
                icon.name: "x"
                LayoutMirroring.enabled: true
                checked: true
                Accessible.name: App.tr("Remove %1", text)
                onClicked: App.act("SetTags", [[extras.host.uid], [], [modelData]], "Library1")
            }
        }
    }

    ListRow {
        id: inLists

        Layout.fillWidth: true
        kind: "expand"
        off: extras.lists.length === 0
        text: App.tr("In hand-picked lists")
        value: extras.lists.length === 0 ? App.trc("list", "None") : String(extras.lists.length)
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
