import QtQuick
import io.github.reiwand.app

Empty {
    id: none

    required property var catalog
    required property var bar

    x: parent && parent.x > Look.margin ? Look.e8 - Look.margin : 0
    title: App.tr("No repositories")
    text: App.tr("A repository brings wallpapers to explore and install; the bundled examples need no connection.")
    action: App.tr("Add the bundled examples")
    actionIcon: "plus"
    other: App.tr("Add a repository")
    otherIcon: "link-simple"
    onActed: catalog.examples()
    onOthered: bar.add(none.second)
}
