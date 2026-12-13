import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function made(kind, broken) {
        return {
            "target": "",
            "covers": check.page.covers,
            "entry": {
                "uid": "01J9Z0X9Z6Q7X4F3K5E1V0R1MS",
                "title": "Shown",
                "kind": kind,
                "missing": false,
                "broken": broken
            }
        };
    }

    function offered(kind, broken) {
        const fake = made(kind, broken);
        const card = Qt.createComponent("LibraryCard.qml").createObject(page, {
            "page": fake
        });
        const menu = Qt.createComponent("LibraryMenu.qml").createObject(page, {
            "page": fake
        });
        menu.ask(card);
        const copy = menu.picks.find(p => p.kind === "copy");
        const found = [card.copy.visible, menu.list.opened, copy.text, copy.off === true];
        menu.list.close();
        card.destroy();
        menu.destroy();
        return found.join("|");
    }

    function retried() {
        const menu = Qt.createComponent("LibraryMenu.qml").createObject(page, {
            "page": made("image", "")
        });
        menu.entry = made("image", "").entry;
        const plain = menu.picks.some(p => p.kind === "retry");
        menu.layering = {
            "state": "failed",
            "file": "/pictures/hill.png"
        };
        const retry = menu.picks.find(p => p.kind === "retry");
        const every = menu.picks.some(p => p.kind === "lockEvery");
        menu.destroy();
        must(every === App.outputs.length > 1, "the menu offers every lock screen only with several screens");
        must(!plain, "a picture whose layers did not fail offers to try them again");
        must(retry && retry.text === App.trc("layers", "Try again"), "a picture whose layers failed does not offer to try again");
    }

    function unread() {
        const card = Qt.createComponent("LibraryCard.qml").createObject(page, {
            "page": made("scene", "cut short")
        });
        const damaged = card.said(card.entry);
        card.unread.lost = true;
        card.unread.mine = true;
        card.unread.total = 3;
        const found = [card.said(card.entry), card.unread.visible, card.unread.text, card.unread.confirm.title];
        card.unread.total = 1;
        found.push(card.unread.visible);
        card.destroy();
        must(damaged === App.tr("Could not open this scene: the file is damaged"), "a damaged scene does not say so: " + damaged);
        must(found.join("|") === [App.tr("This version of Reiwand cannot read this scene"), "true", App.tr("Remove all %1 this version of Reiwand cannot read…", 3), App.tr("Remove the %1 imported wallpapers this version of Reiwand cannot read?", 3), "false"].join("|"), "a scene this version cannot read does not say so, does not offer to remove all of them, or offers it for one alone: " + found.join("|"));
        const gone = made("scene", "");
        gone.entry.missing = true;
        const others = [gone, made("image", "cut short")].map(fake => {
            const other = Qt.createComponent("LibraryCard.qml").createObject(page, {
                "page": fake
            });
            other.unread.total = 3;
            const shown = other.unread.visible;
            other.destroy();
            return shown;
        });
        must(!others.some(shown => shown), "a wallpaper with a missing file or another fault offers to remove all that cannot be read: " + others.join("|"));
    }

    function fits() {
        const lengthy = "Show this wallpaper on the lock screen of every screen";
        const menu = Qt.createComponent("OptionMenu.qml").createObject(page, {
            "options": [
                {
                    "text": "Set",
                    "icon": "image"
                }
            ]
        });
        menu.open();
        const plain = menu.width;
        menu.close();
        menu.options = [
            {
                "text": lengthy,
                "icon": "lock-simple"
            },
            {
                "text": lengthy,
                "icon": "lock-simple",
                "off": true,
                "reason": lengthy + ", " + lengthy
            }
        ];
        menu.open();
        const found = [plain, menu.width >= menu.needed() || menu.width === 2 * Look.menuSmall, menu.width > Look.menuSmall, menu.width <= 2 * Look.menuSmall];
        menu.close();
        menu.destroy();
        must(found.join("|") === [Look.menuSmall, true, true, true].join("|"), "a menu does not take the width of its longest entry, between its usual width and twice that: " + found.join("|"));
    }

    function exercise() {
        fits();
        retried();
        unread();
        const scene = offered("scene", "");
        must(scene === ["true", "true", App.tr("Edit a copy…"), "false"].join("|"), "a scene of the library does not offer to edit a copy on its card and its menu: " + scene);
        const picture = offered("image", "");
        must(picture === ["false", "true", App.tr("Edit a copy…"), "true"].join("|"), "a picture of the library offers to edit a copy: " + picture);
        const hurt = offered("scene", "cut short");
        must(hurt.startsWith("false|true|") && hurt.endsWith("|true"), "a damaged scene offers to edit a copy: " + hurt);
        must(!page.covers.menu.picks.some(p => p.kind === "edit"), "the menu of the library offers to open the original");
    }
}
