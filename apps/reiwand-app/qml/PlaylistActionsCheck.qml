import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function rotation() {
        const row = page.editor.rotating;
        must(row !== undefined && row.visible, "the rotation of a running list is not on its page");
        must((page.actions ?? []).length === 0, "the actions of the list hide behind a menu of the page");
        const words = (row.words ?? []).map(word => word.text);
        must(words.join("|") === [App.tr("Pause the list"), App.tr("Stop")].join("|"), "the rotation row does not offer Pause the list and Stop in words: " + words.join("|"));
        const bar = Qt.createComponent("NowPlayback.qml").createObject(page, {
            "screen": "DP-1",
            "info": {},
            "playlist": page.playlist
        });
        const icon = bar.stopper.icon;
        bar.destroy();
        must(row.words[0].icon === icon, "the pause of the list has another icon than in the header: " + row.words[0].icon + " and " + icon);
        must(row.note === page.shelf.note(page.playlist) && row.note !== "", "the rotation row does not say when the list changes");
    }
}
