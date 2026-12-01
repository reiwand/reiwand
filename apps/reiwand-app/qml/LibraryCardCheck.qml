import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function exercise() {
        const shell = applicationWindow().shell;
        const hints = shell.hints;
        must(hints.visible && hints.width > 0, "the library shows no key hints to keep the card away from");
        const card = Qt.createComponent("LibraryCard.qml").createObject(shell, {
            "page": page
        });
        const at = hints.mapToItem(shell, 0, 0);
        card.x = at.x - card.deeds.width / 2;
        card.y = at.y - card.deeds.y;
        const crossed = [card.crowds, page.crowded, hints.visible];
        card.x = 0;
        card.y = 0;
        const apart = [card.crowds, page.crowded, hints.visible];
        card.destroy();
        must(crossed.join() === "true,true,false", "the key hints stay drawn over the actions of a card that reaches them: " + crossed.join());
        must(apart.join() === "false,false,true", "the key hints do not come back once the card is clear of them: " + apart.join());
    }
}
