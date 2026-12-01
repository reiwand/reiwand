import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Controls.impl
import io.github.reiwand.app

FocusScope {
    id: item

    required property Item owner
    required property var modelData
    required property int index
    readonly property var drag: owner.drag
    readonly property bool lit: activeFocus
    readonly property bool chosen: owner.chosen.includes(index)
    readonly property alias handle: handle
    readonly property alias badge: badge

    x: Look.rowSide
    width: owner.width - Look.rowSide
    implicitHeight: Look.sublistHeight
    activeFocusOnTab: true
    Accessible.role: Accessible.ListItem
    z: drag.held === index ? 1 : 0
    Accessible.name: [modelData.name, modelData.where ?? "", modelData.problem ?? "", chosen ? App.trc("covers", "chosen") : ""].filter(part => part !== "").join(", ")
    Accessible.description: [owner.removeText !== "" ? App.tr("Delete removes it") : "", owner.movable ? App.tr("Ctrl+Up and Ctrl+Down change its place") : ""].filter(part => part !== "").join(". ")
    Keys.onUpPressed: event => owner.step(index, -1, event.modifiers)
    Keys.onDownPressed: event => owner.step(index, 1, event.modifiers)
    Keys.onDeletePressed: {
        if (owner.removeText === "")
            return;
        owner.keep = chosen ? Math.min(...owner.chosen) : index;
        chosen ? owner.chosenRemoved() : owner.removed(index);
    }
    Keys.onSpacePressed: event => {
        event.accepted = owner.choosable;
        if (event.accepted)
            owner.tap(index, Qt.ControlModifier);
    }
    Keys.onEscapePressed: event => {
        event.accepted = owner.chosen.length > 0;
        if (event.accepted)
            owner.unchosen();
    }
    Keys.onPressed: event => {
        event.accepted = owner.choosable && event.key === Qt.Key_A && event.modifiers & Qt.ControlModifier;
        if (event.accepted)
            owner.everything();
    }
    transform: Translate {
        y: drag.held === item.index ? drag.lift : 0
    }

    Rectangle {
        anchors.fill: parent
        topRightRadius: Look.radius
        bottomRightRadius: Look.radius
        color: item.lit ? Look.frost : item.chosen ? Look.nightHigh : "transparent"
    }

    HoverHandler {
        id: hover
    }

    TapHandler {
        id: tap

        enabled: item.owner.choosable
        onTapped: item.owner.tap(item.index, tap.point.modifiers)
    }

    Rectangle {
        width: Look.line
        height: parent.height
        color: item.lit ? Look.frost : Look.nightLine
    }

    RowLayout {
        id: line

        anchors.fill: parent
        anchors.leftMargin: Look.e4
        anchors.rightMargin: Look.rowEnd
        spacing: Look.listGap

        IconImage {
            id: handle

            visible: owner.movable
            sourceSize.width: Look.icon
            sourceSize.height: Look.icon
            name: "handle-sort"
            color: item.lit ? Look.night : Look.mist

            DragHandler {
                target: null
                xAxis.enabled: false
                cursorShape: Qt.SizeVerCursor
                onActiveChanged: active ? drag.begin(item.index, centroid.scenePressPosition, item.height) : drag.end()
                onCentroidChanged: active && drag.follow(centroid.scenePosition)
            }
        }

        Photo {
            id: photo

            visible: item.modelData.picture !== undefined
            Layout.preferredWidth: Look.thumbnail
            Layout.preferredHeight: Look.thumbnail * 9 / 16
            corner: Look.radiusSmall
            source: item.modelData.picture ?? ""
            sourceSize.width: Look.thumbnail * 2
        }

        Text {
            Layout.maximumWidth: implicitWidth
            Layout.preferredWidth: implicitWidth
            elide: Text.ElideRight
            font.family: Look.textFont
            font.pixelSize: Look.tBody
            color: item.lit ? Look.night : Look.frost
            textFormat: Text.PlainText
            text: item.modelData.name
        }

        Text {
            visible: (item.modelData.where ?? "") !== ""
            font.family: Look.textFont
            font.pixelSize: Look.tFoot
            color: item.lit ? Look.night : Look.mist
            text: "· " + (item.modelData.where ?? "")
        }

        Text {
            visible: (item.modelData.problem ?? "") !== ""
            font.family: Look.textFont
            font.pixelSize: Look.tFoot
            color: Tone.of("coral", item.lit, Look.coral)
            text: "· " + (item.modelData.problem ?? "")
        }

        Item {
            Layout.fillWidth: true
        }

        QQC2.Button {
            id: remove

            visible: owner.removeText !== ""
            opacity: item.lit || hover.hovered ? 1 : 0
            flat: true
            focusPolicy: Qt.NoFocus
            text: owner.removeText
            icon.name: "x"
            icon.color: item.lit ? Look.night : Look.mist
            Accessible.name: owner.removeText + " " + item.modelData.name
            onClicked: owner.removed(item.index)
            contentItem: IconLabel {
                spacing: Look.buttonGap
                icon: remove.icon
                text: remove.text
                font: remove.font
                color: item.lit ? Look.night : Look.frost
            }
        }
    }

    Rectangle {
        id: badge

        visible: item.chosen && photo.visible
        x: line.x + photo.x - width / 3
        y: line.y + photo.y - height / 3
        width: Look.icon
        height: Look.icon
        radius: width / 2
        color: item.lit ? Look.night : Look.frost

        IconImage {
            anchors.centerIn: parent
            sourceSize.width: Look.icon * 0.7
            sourceSize.height: Look.icon * 0.7
            name: "check"
            color: item.lit ? Look.frost : Look.night
        }
    }
}
