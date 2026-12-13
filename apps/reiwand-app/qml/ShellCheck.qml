import QtQuick
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

QtObject {
    id: check

    required property var host
    readonly property var shell: host.shell
    readonly property var allowed: ["left", "right", "up", "down", "Intro", "Esc", "Tab", "Ctrl+Z"]
    readonly property Component blank: Component {
        Kirigami.Page {}
    }

    function fail(what) {
        throw new Error("shell: " + what);
    }

    function words() {
        return host.shell.menu.all.map(entry => entry[1]).join(",");
    }

    function menu() {
        const wanted = ["Library", "Explore", "Lists", "Sources", "Create", "Settings", "Account"].map(word => App.tr(word)).join(",");
        if (words() !== wanted)
            fail("the menu reads " + words());
        for (let page = 0; page < host.pages.length; page++) {
            host.showPage(page);
            const marked = shell.menu.all.map((entry, at) => shell.menu.word(at)).filter(word => word.current);
            if (marked.length !== 1 || marked[0].page !== shell.menu.owner(page))
                fail("page " + page + " marks " + marked.length + " menu words");
        }
    }

    function seat(page) {
        host.showPage(page);
        const at = shell.menu.word(0).mapToItem(null, 0, 0);
        return [Look.menuWidth, Look.tMenu, Look.margin, Look.marginTop, at.x, at.y].join(",");
    }

    function steady() {
        host.showPage(0);
        shell.titleFrame.need = host.height + 1000;
        const first = seat(0);
        for (let page = 1; page < host.pages.length; page++) {
            const found = seat(page);
            if (shell.kind !== "work" && found !== first)
                fail("the left menu of page " + page + " is not where it is on page 0: " + found + " against " + first);
        }
        shell.titleFrame.known = 0;
        shell.titleFrame.needs = ({});
        shell.titleFrame.need = 0;
        host.showPage(0);
        if (host.minimumWidth < Kirigami.Units.gridUnit * 62 || host.minimumHeight < Kirigami.Units.gridUnit * 38)
            fail("the window may be smaller than its pages need");
    }

    function hints(what) {
        const keys = [].concat(...shell.hints.model.map(hint => hint.keys));
        const stray = keys.filter(key => !allowed.includes(key));
        if (stray.length > 0)
            fail(what + " hints show the keys " + stray.join(","));
        return keys;
    }

    function keyboard() {
        host.showPage(0);
        shell.menu.forceActiveFocus(Qt.TabFocusReason);
        const onMenu = hints("menu");
        if (!onMenu.includes("up") || !onMenu.includes("Intro"))
            fail("the menu hints miss the arrows or Intro: " + onMenu.join(","));
        host.pageStack.currentItem.forceActiveFocus(Qt.TabFocusReason);
        const onPage = hints("page");
        if (!onPage.includes("Esc"))
            fail("the page hints miss Esc: " + onPage.join(","));
        if (!shell.hints.visible)
            fail("the hints line is hidden on a title screen");
        const cap = Qt.createComponent("KeyCap.qml").createObject(check.host, {
            "key": "Intro"
        });
        const word = cap.shown;
        cap.destroy();
        if (word !== App.trc("key", "Enter"))
            fail("the Enter key reads " + word + " in the hints instead of " + App.trc("key", "Enter"));
    }

    function seated(kind, frame) {
        if (host.kind !== kind || !frame.visible)
            fail("the " + kind + " skeleton is not shown");
        if (host.pageStack.parent !== frame.seat)
            fail("the page does not sit in the " + kind + " skeleton");
        for (const other of [shell.titleFrame, shell.optionsFrame, shell.workFrame])
            if (other !== frame && other.visible)
                fail("two skeletons show at once");
    }

    function rapid() {
        host.reach(0);
        const rest = host.pageStack.currentItem.mapToItem(shell, 0, 0).x;
        for (const page of [1, 7, 3, 7, 4, 0, 7])
            host.reach(page);
        host.reach(7);
        if (host.current !== 7 || host.pageStack.depth !== 1)
            fail("after rapid switches the page is " + host.current + " with depth " + host.pageStack.depth);
        const kept = host.pageStack.currentItem;
        host.reach(7);
        if (host.pageStack.currentItem !== kept)
            fail("choosing the shown page rebuilt it");
        host.reach(0);
        const back = host.pageStack.currentItem.mapToItem(shell, 0, 0).x;
        if (host.pageStack.columnView.contentX !== 0 || back !== rest)
            fail("the page is not at rest: contentX " + host.pageStack.columnView.contentX + ", x " + back + " against " + rest);
    }

    function skeletons() {
        host.showPage(4);
        seated("title", shell.titleFrame);
        host.showPage(5);
        seated("options", shell.optionsFrame);
        if (shell.optionsFrame.sections.length !== 0 || shell.optionsFrame.page.words.length !== 3)
            fail("the settings do not show their three tabs");
        shell.notices.clear();
        host.showPassiveNotification("probe");
        const notice = shell.notices;
        notice.forceLayout();
        if (notice.height === 0 || notice.y + notice.height > shell.hints.y + 1 || notice.y + notice.height < shell.hints.y - Look.e6)
            fail("a notice of an options screen is not at the foot of the panel above the keys: " + notice.y + " " + notice.height + " against " + shell.hints.y);
        notice.hide();
        host.showPage(0);
        host.work(blank);
        seated("work", shell.workFrame);
        if (shell.hints.visible || shell.menu.visible && shell.menu.parent.visible)
            fail("the work skeleton shows the menu or the hints");
        if (shell.workFrame.backButton.text !== App.tr("Library"))
            fail("the way back reads " + shell.workFrame.backButton.text);
        shell.notices.clear();
        host.showPassiveNotification("probe");
        if (shell.notices.text !== "probe")
            fail("a notice does not reach the notice place");
        shell.notices.hide();
        shell.workFrame.backButton.clicked();
        if (host.current !== -1 || shell.notices.text !== App.tr("Going back to %1…", App.tr("Library")))
            fail("the way back does not say at once that it is going back: " + host.current + " " + shell.notices.text);
        host.leaving.stop();
        host.leaving.triggered();
        if (host.current !== 0)
            fail("the way back opened page " + host.current);
    }

    function tones() {
        const fixed = JSON.parse(Look.bridge.derive(""));
        const keys = ["night", "nightHigh", "nightLine", "mist", "mistLow", "moon", "moonDeep", "veil"];
        const lost = keys.filter(key => fixed[key] === undefined);
        if (lost.length > 0)
            fail("the derived tones miss " + lost.join(","));
    }

    function exercise() {
        menu();
        steady();
        keyboard();
        rapid();
        skeletons();
        tones();
        destroy();
    }
}
