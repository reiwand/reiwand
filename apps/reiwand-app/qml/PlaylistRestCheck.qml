import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function entering() {
        const level = page.level;
        page.level = "hand";
        const all = CheckKit.find(page.editor.list.hand, item => item.text === App.tr("Remove all"));
        const probe = Qt.createQmlObject("import QtQuick; import QtQuick.Controls; Button { property bool ownsEnter: true; property int entered: 0; property int clicks: 0; text: 'probe'; Keys.onSpacePressed: event => event.accepted = true; Keys.onReturnPressed: entered++; onClicked: clicks++ }", page);
        probe.forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Return, 0);
        App.backend.press(Qt.Key_Space, 0);
        const seen = [probe.entered, probe.clicks];
        probe.destroy();
        page.level = level;
        must(all.ownsEnter === true, "Remove all leaves Enter to the window, which turns it into the Space it ignores");
        must(seen.join() === "1,0", "a button that owns Enter does not get it, or Space still clicks it: " + seen.join());
    }

    function exercise() {
        entering();
    }
}
