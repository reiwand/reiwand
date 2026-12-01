import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var host

    function fail(what) {
        throw new Error("callout: " + what);
    }

    function exercise() {
        const room = host.contentItem;
        const button = Qt.createQmlObject("import QtQuick.Controls as QQC2; QQC2.Button { x: 300; y: 120; text: 'Add' }", room);
        const panel = Qt.createComponent("SmallPanel.qml").createObject(room, {
            "title": "Add",
            "opener": button
        });
        const menu = Qt.createQmlObject("import QtQuick.Controls as QQC2; QQC2.Menu { QQC2.MenuItem { text: 'One' } }", room);
        try {
            const centre = button.mapToItem(null, button.width / 2, button.height);
            panel.open();
            const beak = panel.background;
            beak.aim();
            const tip = beak.mapToItem(null, beak.point, beak.topBeak);
            if (beak.side !== "top" || Math.abs(tip.x - centre.x) > 1 || Math.abs(tip.y - centre.y - beak.beak) > 1)
                fail("a panel opened from a button has no beak on the button: " + [beak.side, tip.x, centre.x, tip.y, centre.y].join());
            if (beak.beak < Look.e3)
                fail("the beak is " + beak.beak + " px high, too small to see at scale 1: the guide gives 12");
            panel.close();
            menu.popup(button, 0, button.height);
            menu.background.aim();
            const point = menu.background.mapToItem(null, menu.background.point, 0);
            if (menu.background.side !== "top" || Math.abs(point.x - centre.x) > 1)
                fail("a menu opened under a button has no beak on the button: " + [menu.background.side, point.x, centre.x].join());
            menu.close();
            menu.popup(room, 10, 10);
            menu.background.aim();
            if (menu.background.side !== "")
                fail("a menu opened on the page points at it: " + menu.background.side);
            menu.close();
        } finally {
            panel.destroy();
            menu.destroy();
            button.destroy();
        }
    }
}
