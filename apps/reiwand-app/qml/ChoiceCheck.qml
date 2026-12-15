import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Timer {
    id: check

    required property var host
    property var combo: null

    function must(ok, text) {
        if (!ok)
            throw new Error("choices: " + text);
    }

    function marked(menu) {
        return menu.options.filter(option => option.current === true).length;
    }

    function sweep(item, found) {
        if (item instanceof OptionMenu && item.choosing)
            found.push(item);
        for (const child of item.children ?? [])
            sweep(child, found);
        for (const child of item.contentChildren ?? [])
            if (!(item.children ?? []).includes(child))
                sweep(child, found);
        return found;
    }

    function menus() {
        const row = Qt.createQmlObject('import QtQuick; Item { property string text: "Probe"; property var options: ["One", "Two", "Three"]; property int current: 1; signal chosen(int index) }', host);
        const pick = Qt.createComponent("ListRowPick.qml").createObject(host, {
            "row": row
        });
        must(marked(pick) === 1 && pick.options[1].current === true, "a choice row does not mark the option in use");
        pick.destroy();
        row.destroy();
        const live = sweep(host, []);
        for (const menu of live)
            must(menu.options.length === 0 || marked(menu) === 1, "the menu “" + menu.title + "” marks " + marked(menu) + " options in use");
    }

    function boxes() {
        const shown = Qt.createComponent("SceneChoices.qml").createObject(host, {
            "modelData": {
                "key": "probe",
                "label": "Probe",
                "value": "b",
                "options": [{
                        "value": "a",
                        "label": "A"
                    }, {
                        "value": "b",
                        "label": "B"
                    }]
            }
        });
        combo = shown;
        shown.popup.open();
        start();
    }

    function popped() {
        try {
            closing();
        } finally {
            host.waiting--;
            host.held = host.held.filter(c => c !== check);
        }
    }

    function closing() {
        const list = combo.popup.contentItem;
        list.forceLayout();
        const chosen = list.itemAtIndex(1);
        const other = list.itemAtIndex(0);
        must(other !== null && chosen !== null, "a choice box shows no options");
        other.highlighted = true;
        chosen.highlighted = false;
        must(chosen.chosen === true && other.chosen === false, "pointing at another option moves the mark of a choice box");
        combo.popup.close();
        combo.destroy();
        const plain = Qt.createQmlObject('import QtQuick.Controls; ComboBox { model: ["A", "B", "C"]; currentIndex: 2 }', host);
        plain.popup.open();
        plain.popup.contentItem.forceLayout();
        const item = plain.popup.contentItem.itemAtIndex(2);
        must(item !== null && item.chosen === true, "the style's choice box does not mark the option in use");
        plain.popup.close();
        plain.destroy();
    }

    interval: 300
    onTriggered: popped()

    function exercise() {
        host.waiting++;
        host.held = host.held.concat([check]);
        try {
            menus();
            boxes();
        } catch (error) {
            host.waiting--;
            host.held = host.held.filter(c => c !== check);
            throw error;
        }
    }
}
