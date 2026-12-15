import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.Popup {
    id: panel

    property Item opener
    property Item before: null
    property url cover
    property string title
    property string text
    property string quiet
    property string primary
    property string primaryIcon
    property bool destructive: false
    property bool padded: true
    readonly property real inset: padded ? 0 : Look.listGap + Look.e3
    property bool ready: true
    property Item first: primary !== "" ? main : quiet !== "" ? calm : null
    default property alias content: inside.data
    property alias foot: extra.data
    readonly property real footWidth: width - 2 * Look.e4 - (main.visible ? main.implicitWidth + Look.e2 : 0) - (calm.visible ? calm.implicitWidth + Look.e2 : 0)

    property bool keepOpen: false
    property var hints: {
        const at = body.Window.activeFocusItem;
        const pressed = panel.pressable(at) ? at.text : main.visible && !destructive ? primary : "";
        const press = pressed !== "" ? [{
                "keys": ["Intro"],
                "text": pressed
            }] : [];
        return [{
                "keys": ["Tab"],
                "text": App.tr("Next part")
            }].concat(press, [{
                "keys": ["Esc"],
                "text": App.tr("Close")
            }]);
    }

    signal accepted
    signal rejected

    function accept() {
        keepOpen = false;
        accepted();
        if (!keepOpen)
            close();
    }

    function pressable(item) {
        return !!item && item.pressed !== undefined && item.checkable !== undefined && typeof item.text === "string";
    }

    function pressEnter() {
        const at = body.Window.activeFocusItem;
        if (at === calm) {
            rejected();
            close();
        } else if (at !== main && pressable(at)) {
            if (at.enabled)
                at.clicked();
        } else if (main.visible && ready && (at === main || !destructive)) {
            accept();
        }
    }

    function place() {
        if (!parent)
            return;
        if (!opener) {
            callout.side = "";
            x = (parent.width - width) / 2;
            y = Math.max(Look.e4, (parent.height - implicitHeight) / 2);
            return;
        }
        const below = opener.mapToItem(parent, 0, opener.height);
        const up = below.y + implicitHeight + Look.e4 > parent.height && opener.mapToItem(parent, 0, 0).y - implicitHeight >= Look.e4;
        callout.side = up ? "bottom" : "top";
        x = below.x;
        y = up ? opener.mapToItem(parent, 0, 0).y - implicitHeight : below.y;
    }

    parent: QQC2.Overlay.overlay
    width: Look.smallPanel
    padding: 0
    topPadding: callout.topBeak
    bottomPadding: callout.bottomBeak
    margins: Look.e4
    focus: true
    closePolicy: QQC2.Popup.CloseOnEscape | QQC2.Popup.CloseOnPressOutside
    onAboutToShow: {
        before = opener ? null : (parent ?? body).Window.activeFocusItem;
        place();
    }
    onOpened: (destructive ? (calm.visible ? calm : body) : (first ?? body)).forceActiveFocus(Qt.TabFocusReason)
    onClosed: {
        const back = opener ?? before;
        before = null;
        Qt.callLater(() => {
            if (!back || typeof back.forceActiveFocus !== "function")
                return;
            for (let at = back.Window.activeFocusItem; at; at = at.parent)
                if (at === QQC2.Overlay.overlay)
                    return;
            back.focus = false;
            back.forceActiveFocus(Qt.TabFocusReason);
        });
    }

    background: Callout {
        id: callout

        target: panel.opener
        aiming: false

        Shadow {
            anchors.topMargin: callout.topBeak
            anchors.bottomMargin: callout.bottomBeak
            corner: Look.panelRadius
            kind: "panel"
        }
    }

    contentItem: FocusScope {
        id: body

        readonly property var keyHints: panel.hints
        implicitWidth: panel.width
        implicitHeight: column.implicitHeight
        Accessible.role: Accessible.Dialog
        Accessible.name: panel.title
        Keys.onReturnPressed: panel.pressEnter()
        Keys.onEnterPressed: panel.pressEnter()

        Column {
            id: column

            width: parent.width

            Photo {
                visible: panel.cover.toString() !== ""
                width: parent.width
                height: width * 7 / 16
                source: panel.cover
                corner: Look.panelRadius
                lowCorner: 0
                sourceSize.width: width

                Rectangle {
                    anchors.fill: parent
                    gradient: Gradient {
                        GradientStop {
                            position: 0.4
                            color: Qt.rgba(Look.night.r, Look.night.g, Look.night.b, 0)
                        }
                        GradientStop {
                            position: 1
                            color: Look.night
                        }
                    }
                }
            }

            Column {
                id: inside

                width: parent.width
                padding: panel.padded ? Look.e4 : 0
                spacing: Look.e3

                PanelWords {
                    width: parent.width - 2 * parent.padding
                    owner: panel
                }
            }

            Rectangle {
                visible: panel.quiet !== "" || panel.primary !== "" || extra.children.length > 0
                width: parent.width
                height: Look.line
                color: Look.nightLine
            }

            RowLayout {
                visible: panel.quiet !== "" || panel.primary !== "" || extra.children.length > 0
                width: parent.width - 2 * Look.e4
                x: Look.e4
                height: implicitHeight + 2 * Look.e3
                spacing: Look.e2

                Row {
                    id: extra

                    Layout.fillWidth: true
                    spacing: Look.e2
                }

                QQC2.Button {
                    id: calm

                    visible: panel.quiet !== ""
                    text: panel.quiet
                    onClicked: {
                        panel.rejected();
                        panel.close();
                    }
                }

                QQC2.Button {
                    id: main

                    visible: panel.primary !== ""
                    enabled: panel.ready
                    highlighted: true
                    palette.highlight: panel.destructive ? Look.coral : Look.moon
                    text: panel.primary
                    icon.name: panel.primaryIcon
                    onClicked: panel.accept()
                }
            }
        }
    }
}
