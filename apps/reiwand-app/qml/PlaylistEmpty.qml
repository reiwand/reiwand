import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Item {
    id: empty

    required property var editor
    required property var sources
    readonly property alias words: words
    readonly property alias source: source

    implicitHeight: column.implicitHeight + 2 * Look.e5

    Column {
        id: column

        x: Look.rowSide
        y: Look.e5
        spacing: Look.e3

        Empty {
            id: words

            title: App.tr("This list is empty")
            text: App.tr("Add wallpapers from your library, or a source that fills it by itself: a folder, your library with filters or a provider.")
            action: App.tr("Add wallpapers…")
            actionIcon: "plus"
            onActed: empty.editor.list.added()
        }

        QQC2.Button {
            id: source

            flat: true
            text: App.tr("Add a source")
            onClicked: empty.sources.menu.open()
            Keys.onUpPressed: Keyboard.arrow(source, false)
            Keys.onDownPressed: Keyboard.arrow(source, true)
        }
    }
}
