import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

FocusScope {
    id: shell

    required property var host
    readonly property string kind: host.kind
    readonly property var page: host.pageStack.currentItem
    readonly property var active: kind === "work" ? work : kind === "options" ? options : title
    readonly property alias menu: menu
    readonly property alias notices: notices
    readonly property alias hints: hints
    readonly property alias wallpaper: wallpaper
    readonly property alias titleFrame: title
    readonly property alias optionsFrame: options
    readonly property alias workFrame: work
    readonly property bool routed: (page?.route ?? []).length > 0
    readonly property var keyHints: notices.undoKey.enabled ? ownHints.concat([{
                "keys": ["Ctrl+Z"],
                "text": App.tr("Undo")
            }]) : ownHints
    readonly property var ownHints: kind === "work" ? [] : menu.activeFocus ? [{
            "keys": ["up", "down"],
            "text": App.tr("Move around")
        }, {
            "keys": ["Intro"],
            "text": App.tr("Open")
        }] : popped ? (panelHints(Window.activeFocusItem) ?? [{
                "keys": ["Esc"],
                "text": App.tr("Close")
            }]) : page?.keyHints ?? ([{
            "keys": ["Tab"],
            "text": App.tr("Next part")
        }, {
            "keys": ["Esc"],
            "text": routed ? App.tr("Back") : App.tr("Go to the menu")
        }])
    readonly property bool popped: inPopup(Window.activeFocusItem)

    function panelHints(item) {
        for (let at = item; at && at !== QQC2.Overlay.overlay; at = at.parent)
            if (at.keyHints !== undefined)
                return at.keyHints;
        return undefined;
    }

    function inPopup(item) {
        for (let at = item; at; at = at.parent)
            if (at === QQC2.Overlay.overlay)
                return true;
        return false;
    }

    function stepBack() {
        if (page?.unsearch?.())
            return;
        if (routed && page.routeBack)
            return page.routeBack();
        menu.forceActiveFocus(Qt.ShortcutFocusReason);
    }

    function first(item) {
        for (const child of item?.children ?? []) {
            if (!child.visible || child.enabled === false)
                continue;
            if (child.activeFocusOnTab)
                return child;
            const found = first(child);
            if (found)
                return found;
        }
        return null;
    }

    function arrive() {
        if (!page || (page.activeFocus && shell.Window.activeFocusItem !== page))
            return;
        if (typeof page.enter === "function")
            page.enter();
        else
            first(page)?.forceActiveFocus(Qt.TabFocusReason);
    }

    anchors.fill: parent

    Wallpaper {
        id: wallpaper

        host: shell.host
    }

    Rectangle {
        anchors.fill: parent
        color: Look.night
    }

    Backdrop {
        width: shell.kind === "options" ? Look.menuWidth : shell.width
        height: shell.height
        visible: shell.kind !== "work"
        source: wallpaper.picture
        held: wallpaper.held
        framing: shell.kind === "options" ? 0.06 : 0.7
    }

    Column {
        id: side

        x: Look.margin
        y: Look.marginTop
        z: 2
        visible: shell.kind !== "work"
        spacing: Look.compact ? Look.e5 : Look.e6

        Logo {
        }

        WordMenu {
            id: menu

            current: shell.host.current
            onChosen: page => shell.host.reach(page)
        }
    }

    TitleFrame {
        id: title

        anchors.fill: parent
        visible: shell.kind === "title"
        page: visible ? shell.page : null
        sideBottom: side.y + side.height
        none: wallpaper.none
        onEscaped: shell.stepBack()
    }

    OptionsFrame {
        id: options

        anchors.fill: parent
        visible: shell.kind === "options"
        page: visible ? shell.page : null
        current: shell.host.current
        onEscaped: shell.stepBack()
        onChosen: page => shell.host.showPage(page)
    }

    WorkFrame {
        id: work

        anchors.fill: parent
        visible: shell.kind === "work"
        page: visible ? shell.page : null
        backWord: shell.host.backWord
        onLeave: shell.host.leave()
    }

    Hints {
        id: hints

        z: 3
        x: shell.kind === "title" ? (shell.active?.hintsAt?.x ?? 0) - width : (shell.active?.hintsAt?.x ?? 0)
        y: (shell.active?.hintsAt?.y ?? 0) - height
        visible: shell.kind !== "work" && model.length > 0 && shell.page?.crowded !== true
        model: shell.keyHints
    }

    Notices {
        id: notices

        z: 4
        host: shell.host
        told: shell.active?.page?.tellsService === true
        x: (shell.active?.noticeAt.x ?? 0) - width
        y: (shell.active?.noticeAt.y ?? 0) - (shell.active?.noticeFoot === true ? height : 0)
        width: Math.min(Look.toastWidth, (shell.active?.noticeAt.x ?? 0) - Look.e4)
    }

    Binding {
        target: shell.host.pageStack
        property: "parent"
        value: shell.active?.seat ?? shell
    }

    Binding {
        target: shell.host.pageStack.columnView
        property: "clip"
        value: false
    }

    Binding {
        target: shell.page
        property: "height"
        value: shell.page?.parent?.height ?? 0
        when: shell.page?.skeleton === "options" && !!shell.page.parent
        restoreMode: Binding.RestoreNone
    }
}
