import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function rule(rules, key) {
        for (let at = 0; at < rules.rows.count; at++) {
            if (rules.rows.itemAt(at).key === key)
                return rules.rows.itemAt(at);
        }
        return null;
    }

    function ruling() {
        const rules = page.editor.more.rules;
        const fixed = page.editor.times.rules;
        const kept = rules.playlist;
        rules.playlist = fixed.playlist = Object.assign({}, kept, {
            "rules": Object.assign({}, kept.rules ?? {}, {
                "at": ["08:00"],
                "days": ["Mon"],
                "transition_ms": 1500
            })
        });
        const heard = [];
        const hear = (key, value) => heard.push(key + "=" + value);
        rules.ruled.connect(hear);
        fixed.ruled.connect(hear);
        const apart = [rule(rules, "at") === null, rule(fixed, "days") === null, page.editor.timesRow.value];
        const raw = Array.from({
                "length": rules.rows.count
            }, (_, at) => rules.rows.itemAt(at).row.text).filter(text => text.includes("(") || text.includes("HH:MM"));
        const days = rule(rules, "days");
        const wed = days.days.itemAt(2);
        const shown = [days.row.kind, days.row.note, wed.kind, wed.visible, days.days.itemAt(0).checked];
        days.row.open = true;
        const opened = [wed.visible, days.days.count];
        wed.toggled();
        const at = rule(fixed, "at");
        page.level = "times";
        const times = [at.times.count, at.times.itemAt(0).text, at.times.itemAt(0).words[0].text, at.adder.kind, at.adder.visible, at.adder.off];
        at.adder.edited("25:00");
        at.adder.edited("07:30");
        at.times.itemAt(0).worded(0);
        page.level = "more";
        const length = rule(rules, "transition_ms");
        const lengths = [length.row.kind, length.row.options[0], length.row.options[length.row.current], length.own.visible, length.own.kind, length.own.number];
        length.own.step(1);
        length.row.current = 0;
        length.row.chosen(0);
        rules.ruled.disconnect(hear);
        fixed.ruled.disconnect(hear);
        rules.playlist = fixed.playlist = kept;
        must(apart.join() === "true,true," + (kept.rules?.at ?? []).join(", ") || apart.join() === "true,true," + App.tr("None"), "the fixed times are not on their own level under Changes every: " + apart.join());
        must(raw.length === 0, "the rules of a list still ask for raw formats: " + raw.join(" | "));
        must(shown.join() === ["expand", rules.days.Mon, "switch", "false", "true"].join() && opened.join() === "true,7", "the days of a list are not one row that opens seven switches: " + shown.join() + " " + opened.join());
        must(times.join() === "1,08:00," + App.tr("Remove") + ",field,true,false", "the times of a list are not rows with Remove and an Add a time row: " + times.join());
        const screen = SettingsWords.seconds(Number(App.state.options?.["transition.duration_ms"] ?? 0));
        must(lengths.join() === ["choice", App.tr("Like the screen: %1", screen), App.tr("Its own"), "true", "slider", SettingsWords.seconds(1500)].join(), "the transition does not follow the screen in words, with the screens' slider for its own: " + lengths.join());
        must(heard.join(" ") === "days=Mon,Wed at=07:30,08:00 at= transition_ms=1600 transition_ms=", "the rules do not keep the values they kept before: " + heard.join(" "));
    }

    function refocusing() {
        const editor = page.editor;
        const list = editor.list;
        const level = page.level;
        page.level = "hand";
        const make = uids => uids.map(uid => ({
                            "uid": uid,
                            "title": uid.toUpperCase()
                        }));
        editor.items = make(["a", "b", "c", "d"]);
        list.forceLayout();
        list.chosen = [1, 2];
        list.rows.itemAt(2).forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Delete, 0);
        editor.items = make(["a", "d"]);
        list.forceLayout();
        list.refocus();
        const middle = list.rows.itemAt(1).activeFocus;
        list.chosen = [];
        list.rows.itemAt(1).forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Delete, 0);
        editor.items = make(["a"]);
        list.forceLayout();
        list.refocus();
        const last = list.rows.itemAt(0).activeFocus;
        page.level = level;
        must(middle, "after Delete of the chosen wallpapers no row keeps the focus");
        must(last, "after Delete of the last wallpaper the focus does not go to the one before");
    }

    function steady() {
        const editor = page.editor;
        const list = editor.list;
        const level = page.level;
        page.level = "hand";
        editor.items = ["a", "b", "c"].map(uid => ({
                        "uid": uid,
                        "title": uid.toUpperCase(),
                        "thumb": ""
                    }));
        list.forceLayout();
        const row = list.rows.itemAt(1);
        list.tap(1, Qt.ControlModifier);
        list.forceLayout();
        const count = CheckKit.find(list.hand, item => item.text === App.trc("covers", "1 chosen"));
        const esc = [editor.hints[2].text, page.backHinted, !!CheckKit.find(list.hand, item => item.text === App.trc("key", "Esc"))];
        const shown = [row.badge.visible, row.badge.parent === row, count.font.pixelSize < Look.tRow];
        list.unchosen();
        page.level = level;
        must(shown.join() === "true,true,true", "the chosen mark takes room beside the thumbnail (it moves it) or “N chosen” is bigger than its row: " + shown.join());
        must(esc.join() === [App.tr("Stop choosing"), "false", "false"].join(), "while choosing, Esc is shown with two meanings: " + esc.join());
    }

    function shelf() {
        const target = page.target;
        const index = page.shown.findIndex(p => (p.outputs ?? []).length > 0);
        const idle = page.shown.findIndex(p => (p.outputs ?? []).length === 0);
        const main = CheckKit.find(page.shelf, item => item.runs !== undefined);
        page.shelf.covers.currentIndex = index;
        page.target = page.shown[index].outputs[0];
        const running = [main.text, main.icon.name, page.shelf.caption(page.shown[index]).includes(App.tr("rotating"))];
        page.shelf.covers.currentIndex = idle;
        const stopped = main.text;
        const all = page.playlists;
        page.playlists = all.concat([Object.assign({}, all[idle], {
                "uid": "hollow",
                "count": 0,
                "outputs": []
            })]);
        page.shelf.covers.currentIndex = page.shown.length - 1;
        const reason = CheckKit.find(page.shelf, item => item.text === App.tr("Add wallpapers first"));
        const hollow = [main.enabled, main.highlighted, reason !== null && page.shelf.hollow];
        const was = [page.opened, page.level];
        page.shelf.covers.activated(page.shelf.covers.currentIndex);
        const went = page.opened;
        [page.opened, page.level] = was;
        page.playlists = all;
        page.shelf.covers.currentIndex = 0;
        page.target = target;
        must(running.join() === [App.tr("Stop the list"), "stop-fill", "true"].join(), "a list that rotates offers Start on the shelf: " + running.join());
        must(stopped !== App.tr("Stop the list"), "a stopped list offers to stop");
        must(hollow.join() === "false,false,true", "an empty list offers Start on the shelf, or does not say why it cannot start: " + hollow.join());
        must(went === "hollow", "Enter on an empty list does not open its page: " + went);
        must(main.highlighted, "the shelf does not keep its accented Start");
    }

    function exercise() {
        Qt.createComponent("PlaylistRestCheck.qml").createObject(check, {
                "page": page
            }).exercise();
        Qt.createComponent("PlaylistUndoCheck.qml").createObject(check, {
                "page": page
            }).exercise();
        shelf();
        ruling();
        steady();
        refocusing();
    }
}
