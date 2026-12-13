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
        details(shell, hints);
        damaged();
    }

    function details(shell, hints) {
        const card = Qt.createComponent("LibraryCard.qml").createObject(shell, {
            "page": {
                "target": "",
                "crowder": null,
                "entry": {
                    "uid": "01J9Z0X9Z6Q7X4F3K5E1V0R1MT",
                    "title": "Torn",
                    "kind": "image",
                    "missing": false,
                    "broken": "the picture header is cut short"
                }
            }
        });
        card.more.open = true;
        const at = hints.mapToItem(shell, 0, 0);
        card.x = at.x - card.more.width / 2;
        card.y = at.y - card.more.y - card.more.height + hints.height / 2;
        const open = card.crowds;
        card.more.open = false;
        const shut = card.crowds;
        card.destroy();
        must([open, shut].join() === "true,false", "the key hints stay drawn over the open Details of a card: " + [open, shut].join());
    }

    function damaged() {
        const card = Qt.createComponent("LibraryCard.qml").createObject(page, {
            "page": {
                "target": "",
                "entry": {
                    "uid": "01J9Z0X9Z6Q7X4F3K5E1V0R1MS",
                    "title": "Lost",
                    "kind": "scene",
                    "missing": false,
                    "broken": "the picture header is cut short"
                }
            }
        });
        const found = [card.hurt, card.main, card.said(card.entry)];
        card.destroy();
        must(found.join("|") === ["true", App.tr("Show in folder"), App.tr("Could not open this scene: the file is damaged")].join("|"), "a damaged file does not offer to show its folder or names another kind: " + found.join("|"));
    }
}
