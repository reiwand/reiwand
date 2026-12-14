import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Flickable {
    id: scroll

    QQC2.ScrollBar.vertical: AlwaysBar {
    }

    required property var host
    required property var dialogs
    readonly property Item shown: body.item

    function reveal(item) {
        if (!item || !body.item || !body.item.contains(item.mapToItem(body.item, 0, 0)))
            return;
        const y = item.mapToItem(contentItem, 0, 0).y;
        if (y < contentY)
            contentY = Math.max(0, y - Look.e4);
        else if (y + item.height > contentY + height)
            contentY = y + item.height - height + Look.e4;
    }

    visible: scroll.host.view === "add" || scroll.host.view === "detail" || scroll.host.view === "more" || scroll.host.view === "plugins"
    contentHeight: Math.max(height, body.implicitHeight)
    interactive: contentHeight > height
    clip: true

    Connections {
        target: scroll.host

        function onViewChanged() {
            scroll.contentY = 0;
        }

        function onLevelChanged() {
            scroll.contentY = 0;
        }
    }

    Connections {
        target: scroll.host.Window.window

        function onActiveFocusItemChanged() {
            scroll.reveal(scroll.host.Window.window.activeFocusItem);
        }
    }

    Loader {
        id: body

        width: Math.min(scroll.width, Look.rowsWidth)
        active: scroll.visible && (scroll.host.view === "add" || scroll.host.view === "plugins" || !!scroll.host.chosen.id)
        sourceComponent: scroll.host.view === "add" ? addForm : scroll.host.view === "plugins" ? pluginsForm : scroll.host.view === "more" ? moreForm : detailForm
    }

    Component {
        id: addForm

        SourceAdd {
            kind: scroll.host.kind
            taken: scroll.host.providers.map(p => p.id)
            onDone: scroll.host.open("list")
            onCancelled: scroll.host.routeBack()
            onKeyFiler: scroll.dialogs.filer.open()
        }
    }

    Component {
        id: detailForm

        SourceDetail {
            provider: scroll.host.chosen
            store: scroll.host.store
            onClosed: scroll.host.open("list")
            onRemoved: scroll.host.open("list")
            onKeyAsked: scroll.dialogs.keys.ask(scroll.host.chosen.id)
            onKeyFiler: scroll.dialogs.filer.open()
            onMore: scroll.host.deeper("")
            onListed: App.act("Create", [SourceKinds.heading(scroll.host.chosen), "source:" + scroll.host.chosen.source], "Playlists1", () => App.navigate(1, ""))
        }
    }

    Component {
        id: pluginsForm

        SourcePlugins {
            plugins: scroll.host.plugins
            onClosed: scroll.host.routeBack()
            onChanged: scroll.host.load()
        }
    }

    Component {
        id: moreForm

        SourceMore {
            provider: scroll.host.chosen
            level: scroll.host.level
            onDeeper: next => scroll.host.deeper(next)
            onClosed: scroll.host.routeBack()
        }
    }
}
