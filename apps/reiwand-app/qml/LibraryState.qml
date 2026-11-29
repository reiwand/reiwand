import QtQuick
import io.github.reiwand.app

Item {
    id: state

    required property var page
    required property var bar
    readonly property var library: page.library
    readonly property bool empty: library.total === 0 && !library.loading
    readonly property bool failed: empty && library.error !== ""
    readonly property bool unmatched: empty && !failed && bar.filtered

    readonly property bool starting: library.total === 0 && !library.loading && library.error === "" && !bar.filtered

    readonly property bool alone: starting || failed
    readonly property alias fault: fault
    readonly property alias start: start
    readonly property real low: starting ? start.low : failed ? fault.implicitHeight : 0
    property bool restarting: false
    property string refused

    function restart() {
        restarting = true;
        refused = "";
        App.act("Restart", [], "Service", () => state && (state.restarting = false, state.page.search()), error => state && (state.restarting = false, state.refused = error.name === "io.github.reiwand.Error.NoAnswer" ? App.tr("The service does not answer. It starts again by itself within a minute.") : error.message));
    }

    visible: empty

    Empty {
        id: none

        readonly property bool hearts: state.bar.favorite === true && state.bar.text === "" && state.bar.kind === "" && state.bar.tag === ""

        visible: !state.failed && state.unmatched
        title: none.hearts ? App.tr("No favorites yet") : state.bar.text !== "" ? App.tr("Nothing matches “%1”", state.bar.text) : App.tr("Nothing matches these filters")
        text: none.hearts ? App.tr("Mark a wallpaper with “Favorite” on its card, in its options or on the wallpaper in use, and it shows here.") : App.tr("Try other words, or look in every kind of wallpaper.")
        action: App.tr("Clear the filters")
        actionIcon: "x"
        onActed: state.bar.clear()
    }

    FirstStart {
        id: start

        visible: state.starting
        focus: state.starting
        width: state.width
        height: state.height
        run: first
        page: state.page
        adder: folders
        importer: state.bar?.tools?.dialogs?.importer ?? null
    }

    FirstRun {
        id: first

        bare: state.starting
    }

    Chooser {
        id: folders

        mode: Chooser.Folder
        onAccepted: App.act("AddSource", [App.path(selectedFolder), true], "Library1")
    }

    Timer {
        interval: 3000
        repeat: true
        running: state.failed && state.visible
        onTriggered: state.page.search()
    }

    Failure {
        id: fault

        readonly property bool banded: (state.page.band?.width ?? 0) > 0

        y: banded ? Math.max(0, state.height - height) : 0
        visible: state.failed
        focus: state.failed
        primary: true
        actionIcon: "arrow-clockwise"
        Keys.onReturnPressed: state.restarting || state.restart()
        Keys.onEnterPressed: state.restarting || state.restart()
        title: App.tr("The wallpaper service does not answer")
        text: state.refused !== "" ? App.tr("The service could not be started from here. The details say why; this page comes back by itself when the service answers.") : App.tr("Your library and the wallpapers of your desktop depend on it. Restarting it is usually enough; what you had set is not lost.")
        big: true
        details: [state.refused, state.library.error].filter(line => line !== "").join("\n")
        action: state.restarting ? App.tr("Restarting the service…") : App.tr("Restart the service")
        onActed: state.restarting || state.restart()
    }
}
