import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var page
    property PlaylistSourcesCheck sources: PlaylistSourcesCheck {
        page: check.page
    }
    property PlaylistHandCheck hand: PlaylistHandCheck {
        page: check.page
    }
    property PlaylistActionsCheck actions: PlaylistActionsCheck {
        page: check.page
    }
    property PlaylistOrderCheck order: PlaylistOrderCheck {
        page: check.page
    }
    property PlaylistRulesCheck ruling: PlaylistRulesCheck {
        page: check.page
    }

    function must(ok, text) {
        if (!ok)
            throw new Error(text);
    }

    function keys() {
        must(page.shown.length > 1, "the playlists page shows fewer than two playlists to move between");
        page.shelf.covers.view.forceActiveFocus(Qt.TabFocusReason);
        App.backend.press(Qt.Key_Right, 0);
        must(page.shelf.covers.currentIndex === 1, "the Right key does not move to the next playlist");
        App.backend.press(Qt.Key_Left, 0);
        must(page.shelf.covers.currentIndex === 0, "the Left key does not move back to the first playlist");
    }

    function rotating() {
        const sea = {
            "uid": "x",
            "name": "Sea",
            "position": 1,
            "count": 6,
            "next_at": Date.now() / 1000 + 400
        };
        const line = Qt.createComponent("NowPlaylist.qml").createObject(page, {
            "screen": "DP-1",
            "playlist": sea
        });
        const text = line.when();
        const brief = line.brief();
        const alone = Array.from(line.list.parent.children).filter(item => item.visible).length === 1;
        const loose = CheckKit.find(line, item => item.wrap !== undefined && item.align !== undefined);
        line.destroy();
        const bar = Qt.createComponent("NowPlayback.qml").createObject(page, {
            "screen": "DP-1",
            "info": {},
            "playlist": sea
        });
        const shown = () => Array.from(bar.children[0].children).filter(item => item.visible && item.text !== undefined).map(item => (item.text || item.tip) + (item.off ? "-" : ""));
        const steered = shown();
        const stopIcon = bar.stopper.icon;
        bar.playlist = null;
        const bare = shown();
        bar.destroy();
        must(text === App.tr("Rotating on your desktop: the list “%1” · next in %2", "Sea", App.tr("%1 min", 7)), "the list in the header is not named in full for screen readers: " + text);
        must(brief === App.tr("List “%1” · %2 of %3", "Sea", 2, 6), "the list in the header is not named List “Name” · N of M: " + brief);
        must(alone && !loose, "the rotating list shares its row with something else, or is a loose sentence again");
        must(steered.join("|") === [App.tr("Previous"), App.tr("Pause"), App.tr("Next"), App.tr("Stop the list")].join("|"), "the playback group is not Previous, Pause, Next, Stop the list: " + steered.join("|"));
        must(stopIcon === "stop-fill", "the stop of the list does not show the stop icon: " + stopIcon);
        must(bare.join("|") === [App.tr("Previous") + "-", App.tr("Pause"), App.tr("Next") + "-", App.tr("Stop the list") + "-"].join("|"), "without a list the playback group does not keep Previous, Next and Stop the list in place, turned off: " + bare.join("|"));
    }

    function creating() {
        page.creator.open();
        const field = CheckKit.find(page.creator.contentItem, item => item instanceof TextInput || item.placeholderText !== undefined);
        const create = CheckKit.find(page.creator.contentItem, item => item.text === App.tr("Create") && item.visible);
        must(field !== null && create !== null, "the new playlist panel lacks its name field or its Create button");
        const boxes = field.parent.children.filter(item => item.placeholderText !== undefined);
        must(boxes.length === 1, "the new playlist panel still asks for a search: " + boxes.length + " fields");
        must(boxes[0].width > page.creator.width * 0.8, "the name field of the new playlist panel is not as wide as the panel");
        must(create.mapToItem(page.creator.contentItem, 0, 0).y > boxes[0].mapToItem(page.creator.contentItem, 0, 0).y + boxes[0].height, "the Create button of the new playlist panel is not below the name");
        page.creator.close();
    }

    function exercise() {
        must(page.loaded && page.playlists.length === 2, "the playlists page did not load the playlists");
        must(page.shelf.filter.words[1].count === page.running.length && page.shelf.filter.words[0].count === 2, "the filter of the playlists does not count every word");
        must(page.bandLow > 0, "the playlists shelf does not use the low band");
        must(page.shelf.entries[0].caption.indexOf(page.shelf.every("30m")) >= 0, "the card of a playlist does not say how often it changes");
        must(page.shelf.every("1h30m") === App.tr("every %1", App.tr("%1 h", 1) + " " + App.tr("%1 min", 30)), "an interval of hours and minutes is shown as written");
        must(page.shelf.every("2d") === App.tr("every %1 days", 2) && page.shelf.every("90m") === App.tr("every %1", App.tr("%1 h", 1) + " " + App.tr("%1 min", 30)), "whole days or minutes past an hour are not said in words");
        page.kind = 1;
        must(page.shown.length === page.running.length, "the filter Running still shows stopped playlists");
        page.kind = 0;
        rotating();
        creating();
        actions.emptyCover();
        const first = page.playlists[0];
        page.opened = first.uid;
        must(page.skeleton === "options" && page.route.length === 2, "editing a playlist does not open its options");
        must(page.shelf.covers.visible === false && page.bandLow === 0, "the shelf stays under the playlist editor");
        actions.rotation();
        actions.editing();
        actions.foot();
        actions.bare();
        sources.exercise();
        order.exercise();
        hand.exercise();
        Qt.createComponent("PlaylistRowCheck.qml").createObject(check, {
            "page": page
        }).exercise();
        must(page.height === page.parent.height && page.height < applicationWindow().height, "the options page of a list is taller than its seat: " + page.height + " against " + page.parent.height);
        page.level = "more";
        must(page.route.length === 3, "the More level of a playlist has no route");
        const rules = (App.schema.rules ?? []).length - 2;
        must(page.editor.more.rows.children.filter(row => row.kind !== undefined).length >= 3, "the More level does not show search and removal as rows");
        must(rules > 0 && page.editor.more.rules.count === rules && page.editor.times.rules.count === 1, "the More level does not show every rule but the interval and the fixed times as a row: " + page.editor.more.rules.count);
        actions.more();
        actions.folders();
        actions.fading();
        ruling.exercise();
        actions.leaving();
        must(page.level === "" && page.opened === first.uid, "going back from More closes the playlist");
        page.routeBack();
        must(page.opened === "", "going back does not return to the shelf");
        const all = page.playlists;
        page.playlists = [];
        must(page.shelf.empty && page.bandLow > 0, "the playlists page shows no empty state in the band without playlists");
        must(!!CheckKit.find(page.shelf, item => item.text === "New list…") && page.title === "Lists", "the page does not call a list a list: " + page.title);
        const empty = page.shelf.nothing;
        must(!CheckKit.find(empty, item => item.text === App.tr("New list…")), "the empty state offers “New list…” a second time, beside the button of the bar");
        must(!CheckKit.find(empty, item => String(item.text ?? "").includes("already exists")), "the empty state says that Favorites exists as a playlist");
        must(!CheckKit.find(empty, item => String(item.text ?? "").includes("Rotate these every…")), "the empty state sends the person to remember a button of another page");
        page.playlists = all;
    }
}
