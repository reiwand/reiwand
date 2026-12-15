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
    readonly property bool lit: activeFocus
    readonly property color ink: lit ? Look.night : Look.frost
    readonly property color soft: lit ? Look.night : Look.mist
    readonly property bool weighable: sources.list.length > 1
    readonly property string weighed: weighable ? App.tr("Weight %1", source.weight) + "\n" + App.tr("%1 % of the changes", sources.share(source)) : ""
    readonly property alias more: more
    readonly property var icons: ({"provider": "globe", "library": "books", "folder": "folder-simple", "hand": "images"})

    function shift(by, modifiers) {
        const to = index + by;
        if (!(modifiers & Qt.ControlModifier))
            Keyboard.arrow(row, by > 0);
        else if (to >= 0 && to < sources.list.length)
            sources.move(index, to);
    }

    implicitHeight: Math.max(Look.rowHeight, label.implicitHeight + Look.e4)
    activeFocusOnTab: true
    Keys.onUpPressed: event => shift(-1, event.modifiers)
    Keys.onDownPressed: event => shift(1, event.modifiers)
    Keys.onLeftPressed: weighable && sources.weigh(index, -1)
    Keys.onRightPressed: weighable && sources.weigh(index, 1)
    Keys.onReturnPressed: source.kind === "hand" ? sources.openHand() : sources.actions.ask(index, more)
    Keys.onEnterPressed: source.kind === "hand" ? sources.openHand() : sources.actions.ask(index, more)
    Keys.onMenuPressed: sources.actions.ask(index, more)
    Keys.onDeletePressed: sources.list.length > 1 && sources.drop(index, more)
    Accessible.role: Accessible.ListItem
    Accessible.name: [sources.name(source), sources.detail(source), weighed.replace("\n", ", ")].filter(part => part !== "").join(", ")
    Accessible.description: source.kind === "folder" ? source.value : ""

    component Caret: IconImage {
        required property int by

        sourceSize: Qt.size(Look.icon, Look.icon)
        color: row.lit ? Look.night : Look.mistLow

        TapHandler {
            onTapped: {
                row.forceActiveFocus(Qt.MouseFocusReason);
                row.sources.weigh(row.index, parent.by);
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: Look.radius
        border.width: 0
        color: row.lit ? Look.frost : hover.hovered ? Look.nightHigh : "transparent"

        Shadow {
            id: lift

            active: row.lit && lift.deep
            kind: "row"
        }
    }

    TapHandler {
        onTapped: {
            row.forceActiveFocus(Qt.MouseFocusReason);
            if (row.source.kind === "hand")
                row.sources.openHand();
        }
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
            isMask: true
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
            visible: row.weighable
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
                    text: App.tr("%1 % of the changes", 100)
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
            text: App.tr("Actions")
            icon.name: "caret-down"
            Accessible.name: App.tr("Actions for %1", row.sources.name(row.source))
            icon.color: row.ink
            onClicked: {
                row.forceActiveFocus(Qt.MouseFocusReason);
                row.sources.actions.ask(row.index, more);
            }
            contentItem: IconLabel {
                spacing: Look.buttonGap
                mirrored: true
                icon: more.icon
                text: more.text
                font: more.font
                color: row.ink
            }
        }
    }
}
