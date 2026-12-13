import QtQuick
import io.github.reiwand.app

Column {
    id: notices

    required property var host
    property string text: ""
    property string tone: ""
    property string action: ""
    property var callback: null
    property var waiting: []
    property Item origin: null
    property bool visited: false
    property string dismissed: ""
    property bool told: false
    readonly property string banner: App.backend.banner
    readonly property bool failing: banner !== "" && banner !== dismissed && !told
    readonly property string refusal: App.backend.lastError
    property string waved: ""
    readonly property bool refusing: refusal !== "" && refusal !== banner && refusal !== waved && !told
    readonly property bool busy: failing
    readonly property alias passive: passive
    readonly property alias clock: later
    readonly property alias refused: refused
    readonly property bool undoable: passive.visible && action === App.tr("Undo") && callback !== null
    readonly property alias undoKey: undoKey
    readonly property alias tabKey: tabKey

    function show(message, timeout, actionText, onAction) {
        const notice = message !== null && typeof message === "object" ? message : {
            "text": message
        };
        if (text !== "" && callback && action === App.tr("Undo")) {
            waiting = waiting.concat([[notice, timeout, actionText, onAction]]);
            return;
        }
        visited = false;
        text = notice.text ?? "";
        tone = notice.tone ?? "";
        action = actionText ?? notice.action ?? "";
        callback = onAction ?? notice.undo ?? null;
        later.interval = typeof timeout === "number" && timeout > 0 ? timeout : timeout === "long" ? Look.noticeLong : Look.noticeShort;
        later.restart();
    }

    function hide() {
        later.stop();
        origin = null;
        text = "";
        callback = null;
        const next = waiting[0];
        waiting = waiting.slice(1);
        if (next)
            show(next[0], next[1], next[2], next[3]);
    }

    function act() {
        const run = callback;
        hide();
        if (run)
            run();
    }

    function reach() {
        origin = Window.activeFocusItem;
        visited = true;
        passive.actionButton.forceActiveFocus(Qt.TabFocusReason);
    }

    function leave(forward) {
        const from = origin;
        origin = null;
        if (from)
            (forward ? from.nextItemInFocusChain(true) : from).forceActiveFocus(forward ? Qt.TabFocusReason : Qt.BacktabFocusReason);
    }

    function clear() {
        waiting = [];
        hide();
    }

    width: Look.toastWidth
    spacing: Look.e2
    Accessible.role: Accessible.StaticText
    onBannerChanged: dismissed = banner === "" ? "" : dismissed
    onRefusalChanged: waved = refusal === "" ? "" : waved

    Shortcut {
        id: undoKey

        sequence: "Ctrl+Z"
        context: Qt.WindowShortcut
        enabled: notices.undoable && notices.host.kind !== "work"
        onActivated: notices.act()
    }

    Shortcut {
        id: tabKey

        sequence: "Tab"
        context: Qt.WindowShortcut
        enabled: undoKey.enabled && !notices.visited
        onActivated: notices.reach()
    }

    Timer {
        id: later

        onTriggered: notices.hide()
    }

    Toast {
        visible: notices.failing
        anchors.right: parent.right
        width: Math.min(notices.width, implicitWidth)
        text: notices.banner.split("\n")[0]
        tone: "coral"
        onClosed: notices.dismissed = notices.banner
    }

    Toast {
        id: refused

        visible: notices.refusing
        anchors.right: parent.right
        width: Math.min(notices.width, implicitWidth)
        text: notices.refusal.split("\n")[0]
        tone: "coral"
        onClosed: notices.waved = notices.refusal
    }

    Toast {
        id: passive

        visible: notices.text !== "" && !notices.busy
        anchors.right: parent.right
        width: Math.min(notices.width, implicitWidth)
        text: notices.text
        tone: notices.tone
        action: notices.action
        onHeldChanged: held ? later.stop() : notices.text !== "" && later.restart()
        hands: notices.origin !== null
        onPassed: forward => notices.leave(forward)
        onActed: notices.act()
        onClosed: notices.hide()
    }
}
