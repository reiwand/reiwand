import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function all(item, test) {
        const found = [];
        const walk = here => {
            if (test(here))
                found.push(here);
            (here.children ?? []).forEach(walk);
        };
        walk(item);
        return found;
    }

    function mixed(editor) {
        editor.playlist = Object.assign({}, editor.playlist, {
            "sources": [
                {
                    "kind": "hand",
                    "value": "",
                    "weight": 3,
                    "count": 24
                },
                {
                    "kind": "library",
                    "value": "kind:scene tag:sea tag:winter rating:>=4 orient:landscape",
                    "weight": 2,
                    "count": 9
                },
                {
                    "kind": "folder",
                    "value": "/media/Photos/Holidays/2026/Mountains in the snow",
                    "weight": 1,
                    "count": 40
                },
                {
                    "kind": "library",
                    "value": "tag:winter",
                    "weight": 1,
                    "count": 0
                }
            ]
        });
        editor.rows.forceLayout();
        return all(editor, item => item.weighed !== undefined && item.source !== undefined);
    }

    function shaping() {
        const editor = page.editor;
        const kept = editor.playlist;
        const rows = mixed(editor);
        const texts = rows.map(row => all(row, item => item.text !== undefined && item.truncated !== undefined));
        const cut = texts.map((list, at) => list.filter(text => text.text === rows[at].weighed && text.truncated).length);
        const path = (texts[2] ?? []).some(text => text.text.includes("/"));
        const ends = rows.map(row => Math.round(row.more.mapToItem(editor, 0, 0).x));
        const bordered = rows.filter(row => [row].concat(Array.from(row.children)).some(item => item.radius !== undefined && (item.radius !== Look.radius || item.border.width > 0)));
        const bare = rows.map(row => all(row, item => item.icon !== undefined && item.text === "" && item.clicked !== undefined && item.visible).length);
        const said = rows.map(row => row.weighed).join("|");
        editor.playlist = kept;
        must(rows.length === 4 && cut.every(n => n === 0), "the weight and share of a source are cut: " + cut.join());
        must(said === [App.tr("Weight %1", 3) + "\n" + App.tr("%1 % of the changes", 50), App.tr("Weight %1", 2) + "\n" + App.tr("%1 % of the changes", 33), App.tr("Weight %1", 1) + "\n" + App.tr("%1 % of the changes", 17), App.tr("Weight %1", 1) + "\n" + App.tr("%1 % of the changes", 0)].join("|"), "a source does not say its weight and its share of the changes: " + said);
        must(!path, "a folder source shows its whole path in the list");
        must(ends.every(x => x === ends[0]), "the controls of the sources are not in one column: " + ends.join());
        must(bordered.length === 0, "a source is drawn as a bordered panel instead of a row");
        must(bare.every(n => n === 0), "a source has a button with an icon and no word: " + bare.join());
    }

    function walking() {
        const editor = page.editor;
        const kept = editor.playlist;
        const rows = mixed(editor);
        const sources = CheckKit.find(editor, item => item.most === 8 && item.actions !== undefined);
        const above = sources.adder.nextItemInFocusChain(false);
        above.forceActiveFocus(Qt.TabFocusReason);
        const path = [];
        for (let step = 0; step < 4; ++step) {
            App.backend.press(Qt.Key_Down, 0);
            path.push(sources.adder.activeFocus ? "add" : rows.findIndex(row => row.activeFocus && row.lit));
        }
        App.backend.press(Qt.Key_Up, 0);
        App.backend.press(Qt.Key_Right, 0);
        const weighed = sources.list.map((source, at) => at === 2 ? Object.assign({}, source, {
                "weight": 2
            }) : source);
        editor.playlist = Object.assign({}, editor.playlist, {
            "sources": weighed
        });
        rows.splice(0, rows.length, ...all(editor, item => item.weighed !== undefined && item.source !== undefined));
        const back = rows.findIndex(row => row.activeFocus);
        App.backend.press(Qt.Key_Return, 0);
        const asked = [sources.actions.opened, sources.actions.opener === rows[2].more, sources.actions.title];
        sources.actions.close();
        sources.adder.forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Down, 0);
        const fromAdd = rows[0].activeFocus;
        rows[2].forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Up, 0);
        App.backend.press(Qt.Key_Up, 0);
        App.backend.press(Qt.Key_Up, 0);
        const top = above.activeFocus && above.text !== undefined;
        editor.playlist = kept;
        must(path.join() === "0,1,2,3", "the arrows do not go from the row above through the sources, lighting each: " + path.join());
        must(back === 2, "the Up arrow does not go back to the source above, or the source loses the focus when its weight changes: " + back);
        must(asked.join() === "true,true," + sources.name(rows[2].source), "Enter on a source does not open its More menu beside it: " + asked.join());
        must(fromAdd, "the Down arrow on Add does not reach the first source");
        must(top, "the Up arrow does not climb from the sources to the row above");
    }

    function alone() {
        const editor = page.editor;
        const kept = editor.playlist;
        editor.playlist = Object.assign({}, kept, {
            "sources": [
                {
                    "kind": "hand",
                    "value": "",
                    "weight": 1,
                    "count": 5
                }
            ]
        });
        editor.rows.forceLayout();
        const rows = all(editor, item => item.weighed !== undefined && item.source !== undefined);
        const shown = rows.length === 1 ? all(rows[0], item => item.visible && (item.name === "caret-left" || item.name === "caret-right" || item.text === App.tr("Weight %1", 1) + "\n" + App.tr("%1 % of the changes", 100))).length : -1;
        const said = rows.length === 1 ? rows[0].Accessible.name : "";
        editor.playlist = kept;
        must(shown === 0, "a list of one source still shows the weight of that source: " + shown);
        must(!said.includes(App.tr("%1 % of the changes", 100)), "a list of one source still says the weight of that source: " + said);
    }

    function opening() {
        const editor = page.editor;
        const kept = editor.playlist;
        const rows = mixed(editor);
        const sources = CheckKit.find(editor, item => item.most === 8 && item.actions !== undefined);
        const folded = all(editor.rows, item => item.kind === "expand" && item.visible).length;
        sources.actions.ask(0, rows[0].more);
        const offered = sources.actions.options.findIndex(option => option.text === App.tr("Edit…"));
        if (offered >= 0)
            sources.actions.chosen(offered);
        sources.actions.close();
        const opened = [page.level, page.route[page.route.length - 1], editor.list.visible];
        page.routeBack();
        sources.focusHand();
        const back = [page.level, rows[0].activeFocus];
        editor.playlist = kept;
        must(folded === 0, "the wallpapers chosen by hand are still a section of the list's page");
        must(opened.join() === "hand," + App.tr("Chosen by hand") + ",true", "Edit… on the source chosen by hand does not open its wallpapers as a second level: " + opened.join());
        must(back.join() === ",true", "going back from the wallpapers chosen by hand does not return to their source: " + back.join());
    }

    function exercise() {
        shaping();
        walking();
        alone();
        opening();
    }
}
