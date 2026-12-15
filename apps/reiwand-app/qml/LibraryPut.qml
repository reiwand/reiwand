import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Row {
    id: put

    required property var page
    property string uid
    property bool hurt: false
    readonly property var screens: App.state.outputs ?? {}
    readonly property bool several: App.outputs.length > 1
    readonly property var showing: App.outputs.filter(name => uid !== "" && String((screens[name] ?? {}).item ?? "") === uid)
    readonly property bool everywhere: App.outputs.length > 0 && showing.length === App.outputs.length
    readonly property alias button: button
    readonly property alias menu: menu

    function go() {
        if (hurt)
            return page.tools.folder(uid);
        if (page.locking)
            return page.activate();
        if (everywhere)
            return;
        if (several)
            return menu.open();
        page.tools.put(uid, "");
    }

    spacing: Look.e3

    QQC2.Button {
        id: button

        highlighted: !put.everywhere || put.hurt || !!put.page.locking
        enabled: put.hurt || !put.everywhere || !!put.page.locking
        icon.name: put.hurt ? "folder-open" : put.everywhere ? "check" : "image"
        text: put.hurt ? App.tr("Show in folder") : put.page.locking ? App.tr("Show on the lock screen") : put.everywhere ? App.tr("On your desktop") : put.several ? App.tr("Set as wallpaper ⌄") : App.tr("Set as wallpaper")
        Accessible.name: put.several && !put.everywhere && !put.hurt ? App.tr("Set as wallpaper") : text
        Accessible.description: put.several && !put.everywhere && !put.hurt ? App.tr("Choose the screens") : ""
        onClicked: put.go()
        Keys.onReturnPressed: put.go()
        Keys.onEnterPressed: put.go()
    }

    PiecesKey {
        visible: button.enabled
        anchors.verticalCenter: parent.verticalCenter
        text: App.trc("key", "Enter")
    }

    OptionMenu {
        id: menu

        opener: button
        title: App.tr("Set as wallpaper")
        options: App.outputs.map(name => ({
                    "text": App.screen(name),
                    "icon": "monitor",
                    "off": put.showing.includes(name),
                    "reason": App.tr("On your desktop")
                })).concat([
            {
                "text": App.tr("All screens"),
                "icon": "squares-four"
            }
        ])
        onAboutToShow: current = options.findIndex((option, at) => menu.usable(at))
        onChosen: index => put.page.tools.put(put.uid, index < App.outputs.length ? App.outputs[index] : "")
    }
}
