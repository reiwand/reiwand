import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Controls.impl
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

FocusScope {
    id: row

    required property var sources
    required property int index
    required property var modelData
    readonly property var source: modelData
    readonly property bool idle: source.count === 0
    readonly property bool lit: false
    readonly property color ink: lit ? Look.night : Look.frost
    readonly property color soft: lit ? Look.night : Look.mist
    readonly property string weighed: App.tr("Weight %1 · %2 %", source.weight, sources.share(source))
    readonly property alias more: more
    readonly property var icons: ({
            "provider": "globe",
            "library": "books",
            "folder": "folder-simple",
            "hand": "images"
        })

    implicitHeight: Math.max(Look.rowHeight, label.implicitHeight + Look.e4)
    Accessible.role: Accessible.ListItem
    Accessible.name: [sources.name(source), sources.detail(source), weighed].join(", ")
    Accessible.description: source.kind === "folder" ? source.value : ""

    component Caret: IconImage {
        required property int by

        sourceSize: Qt.size(Look.icon, Look.icon)
        color: row.lit ? Look.night : Look.mistLow

        TapHandler {
            onTapped: row.sources.weigh(row.index, parent.by)
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: Look.radius
        border.width: 0
        color: row.lit ? Look.frost : hover.hovered ? Look.nightHigh : "transparent"
    }

    HoverHandler {
        id: hover
    }

    QQC2.ToolTip.text: source.value
    QQC2.ToolTip.visible: source.kind === "folder" && hover.hovered
    QQC2.ToolTip.delay: Qt.styleHints.mousePressAndHoldInterval

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: Look.rowSide
        anchors.rightMargin: Look.rowEnd
        spacing: Look.e3

        Kirigami.Icon {
            Layout.preferredWidth: Look.icon
            Layout.preferredHeight: Look.icon
            source: row.icons[row.source.kind] ?? "question"
            color: row.soft
        }

        Column {
            id: label

            Layout.fillWidth: true
            spacing: 2

            Text {
                width: parent.width
                text: row.sources.name(row.source)
                elide: Text.ElideRight
                font.family: Look.titleFont
                font.pixelSize: Look.tRow
                font.weight: row.lit ? Font.Bold : Font.Medium
                color: row.ink
            }

            Text {
                width: parent.width
                text: row.sources.detail(row.source)
                elide: Text.ElideRight
                font.family: Look.textFont
                font.pixelSize: Look.tFoot
                color: row.soft
            }

            StatusLine {
                visible: row.idle && row.sources.list.length > 1
                width: parent.width
                wrap: parent.width
                tone: "amber"
                lit: row.lit
                pixels: Look.tFoot
                ink: Look.mist
                text: App.tr("Nothing to show: its turns go to the other sources until it has wallpapers.")
            }
        }

        RowLayout {
            spacing: Look.valueGap

            Caret {
                name: "caret-left"
                by: -1
                opacity: row.source.weight > 1 ? 1 : 0.4
            }

            Text {
                Layout.minimumWidth: widest.width
                horizontalAlignment: Text.AlignHCenter
                text: row.weighed
                font.family: Look.textFont
                font.pixelSize: Look.tValue
                font.weight: row.lit ? Font.Bold : Font.Medium
                color: row.soft

                TextMetrics {
                    id: widest

                    font.family: Look.textFont
                    font.pixelSize: Look.tValue
                    font.weight: Font.Bold
                    text: App.tr("Weight %1 · %2 %", 10, 100)
                }
            }

            Caret {
                name: "caret-right"
                by: 1
                opacity: row.source.weight < 10 ? 1 : 0.4
            }
        }

        QQC2.Button {
            id: more

            flat: true
            focusPolicy: Qt.NoFocus
            text: App.tr("More")
            icon.name: "caret-down"
            LayoutMirroring.enabled: true
            Accessible.name: App.tr("More about %1", row.sources.name(row.source))
            onClicked: row.sources.actions.ask(row.index, more)
        }
    }
}
