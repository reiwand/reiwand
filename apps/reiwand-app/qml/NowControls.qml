import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ControlButtons {
    id: bar

    required property string screen
    required property var info
    required property string item
    property var page: null
    property bool favorite: false
    readonly property var fits: App.schema.fits ?? []
    readonly property alias options: options
    readonly property alias fitMenu: fitMenu

    label: App.tr("The wallpaper")
    objectName: "nowControls"

    function first() {
        for (const child of bar.controls)
            if (child.visible && child.enabled && child.activeFocusOnTab)
                return child;
        return null;
    }

    function open() {
        const uid = item;
        if (page?.showsOptions === true)
            return page.open(uid);
        const host = applicationWindow();
        host.reach(0);
        host.pageStack.currentItem?.open(uid);
    }

    ControlButton {
        first: true
        visible: bar.item !== ""
        icon: bar.favorite ? "heart-fill" : "heart"
        active: bar.favorite
        text: App.tr("Favorite")
        onClicked: App.act("SetFavorite", [[bar.item], !bar.favorite], "Library1", () => bar && (bar.favorite = !bar.favorite, bar.favorite && applicationWindow().favorited(1)))
    }

    ControlButton {
        id: fit

        first: bar.item === ""
        icon: "frame-corners"
        text: App.tr("How it fits")
        onClicked: fitMenu.open()
    }

    ControlButton {
        id: filter

        icon: "sliders-horizontal"
        active: !!bar.info.filter
        text: App.tr("Filter")
        onClicked: filterPanel.open()
    }

    ControlButton {
        id: options

        visible: bar.item !== "" && bar.page?.showsOptions !== false
        icon: "caret-right"
        trailing: true
        text: App.tr("Options")
        onClicked: bar.open()
    }

    OptionMenu {
        id: fitMenu

        opener: fit
        title: App.tr("How it fits")
        choosing: true
        readonly property bool owned: bar.item !== ""
        readonly property var first: owned ? [App.tr("As the screen: %1", App.value(bar.info.fit))] : []
        readonly property int applied: owned ? (bar.info.own_fit ? bar.fits.indexOf(bar.info.own_fit) + 1 : 0) : Math.max(0, bar.fits.indexOf(bar.info.fit))
        options: first.concat(bar.fits.map(name => App.value(name))).map((text, index) => ({
                    "text": text,
                    "current": index === applied
                }))
        current: applied
        onChosen: index => {
            close();
            if (owned)
                App.act("SetFit", [[bar.item], index === 0 ? "none" : bar.fits[index - 1]], "Library1");
            else
                App.act("SetWallpaper", ["", bar.screen, bar.fits[index]]);
        }
    }

    SmallPanel {
        id: filterPanel

        opener: filter
        title: App.tr("Filter")

        OutputFilter {
            width: parent.width
            host: ({
                    "daemon": App,
                    "name": bar.screen,
                    "info": bar.info
                })
        }
    }
}
