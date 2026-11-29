import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Rectangle {
    id: row

    required property var sources
    required property int index
    required property var modelData
    readonly property var source: modelData
    readonly property bool idle: source.count === 0
    readonly property var icons: ({
            "provider": "globe",
            "library": "books",
            "folder": "folder-simple",
            "hand": "images"
        })

    implicitHeight: line.implicitHeight + 2 * Look.e3
    radius: Look.panelRadius
    color: Look.nightHigh
    border.width: idle ? Look.line : 0
    border.color: Look.amber
    Accessible.name: [sources.name(source), sources.detail(source)].join(", ")

    RowLayout {
        id: line

        anchors.fill: parent
        anchors.margins: Look.e3
        spacing: Look.e3

        Kirigami.Icon {
            Layout.preferredWidth: Look.icon
            Layout.preferredHeight: Look.icon
            source: row.icons[row.source.kind] ?? "question"
            color: Look.frost
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Text {
                Layout.fillWidth: true
                text: row.sources.name(row.source)
                font.family: Look.textFont
                font.pixelSize: Look.tBody
                font.weight: Font.DemiBold
                color: Look.frost
                elide: Text.ElideRight
            }

            Text {
                Layout.fillWidth: true
                text: row.sources.detail(row.source) + (row.sources.list.length > 1 && !row.idle ? " · " + App.tr("%1 % of the changes", row.sources.share(row.source)) : "")
                font.family: Look.textFont
                font.pixelSize: Look.tFoot
                color: Look.mist
                elide: Text.ElideMiddle
            }

            Text {
                Layout.fillWidth: true
                visible: row.idle && row.sources.list.length > 1
                text: App.tr("Nothing to show: its turns go to the other sources until it has wallpapers.")
                font.family: Look.textFont
                font.pixelSize: Look.tFoot
                color: Look.amber
                wrapMode: Text.Wrap
            }
        }

        QQC2.ToolButton {
            icon.name: "minus"
            enabled: row.source.weight > 1
            Accessible.name: App.tr("Less weight")
            onClicked: row.sources.weigh(row.index, -1)
        }

        Text {
            text: App.tr("Weight %1", row.source.weight)
            font.family: Look.textFont
            font.pixelSize: Look.tFoot
            color: Look.frost
        }

        QQC2.ToolButton {
            icon.name: "plus"
            enabled: row.source.weight < 10
            Accessible.name: App.tr("More weight")
            onClicked: row.sources.weigh(row.index, 1)
        }

        QQC2.ToolButton {
            visible: row.source.kind === "library"
            icon.name: "pencil-simple"
            text: App.tr("Edit")
            onClicked: row.sources.library.edit(row.index)
        }

        QQC2.ToolButton {
            visible: row.sources.list.length > 1
            icon.name: "caret-up"
            enabled: row.index > 0
            Accessible.name: App.tr("Move up")
            onClicked: row.sources.editor.edit("MoveSource", [row.index, row.index - 1])
        }

        QQC2.ToolButton {
            id: drop

            visible: row.sources.list.length > 1
            icon.name: "x"
            Accessible.name: App.tr("Remove %1", row.sources.name(row.source))
            onClicked: row.sources.drop(row.index, drop)
        }
    }
}
