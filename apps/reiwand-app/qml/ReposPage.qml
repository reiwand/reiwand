import QtQuick
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Kirigami.Page {
    id: page

    readonly property bool trouble: catalog.troubled !== "" || installer.failure !== null
    readonly property real bandLow: bar.height + lower.spacing + (trouble ? failure.implicitHeight : none.visible ? none.implicitHeight : shelf.implicitHeight)
    readonly property real bandHigh: bandLow
    readonly property real upperHeight: upperBlock.visible ? upperBlock.implicitHeight : 0
    readonly property real bandFrom: upperBlock.visible ? Math.min(upper.y, band.y) : band.y
    readonly property Component now: Item {}
    property rect band
    property rect upper
    property bool full
    property bool open
    property int at
    readonly property var pkg: catalog.chosen[at] ?? null
    readonly property alias catalog: catalog
    readonly property alias installer: installer
    readonly property alias upperBlock: upperBlock
    readonly property alias bar: bar
    readonly property alias shelf: shelf
    readonly property alias grid: grid
    readonly property alias failure: failure
    readonly property alias menu: menu
    readonly property var keyHints: trouble || none.visible ? undefined : bar.focused ? [SettingsPlaces.pair(["down"], App.tr("Back to the wallpapers"))] : full ? [SettingsPlaces.pair(["left", "right", "up", "down"], App.tr("Move around")), SettingsPlaces.pair(["Esc"], App.tr("See the shelf"))] : [SettingsPlaces.pair(["left", "right"], App.tr("Move around")), SettingsPlaces.pair(["down"], App.tr("See all"))]

    function enter() {
        (shelf.visible ? shelf : grid.visible ? grid : none.visible ? none.button : failure).forceActiveFocus(Qt.TabFocusReason);
    }

    function exercise() {
        ["ExploreCheck", "RepoAddCheck", "ExploreMenuCheck"].forEach(name => Qt.createComponent(name + ".qml").createObject(page, {
                "page": page
            }).exercise());
    }

    function flip() {
        full = !full;
        open = false;
        Qt.callLater(() => page && (page.full ? grid : shelf).forceActiveFocus());
    }

    title: App.tr("Explore")
    padding: 0
    background: null
    actions: uploader.shown ? uploader.actions : []
    onAtChanged: open = false
    onOpenChanged: open && !full && shelf.forceActiveFocus()
    Keys.onEscapePressed: event => (event.accepted = full || open) && (full ? flip() : open = false)

    Browse {
        id: catalog
    }

    Installer {
        id: installer
    }

    ExploreUpper {
        id: upperBlock

        x: page.upper.x + Math.max(0, page.upper.width - width)
        y: page.upper.y
        visible: !page.full && !page.catalog.fresh
        catalog: page.catalog
        installer: page.installer
        publisher: uploader
    }

    Column {
        id: lower

        x: page.full ? 0 : page.band.x
        y: page.full ? 0 : page.band.y
        width: page.full ? page.width : page.band.width
        spacing: Look.e4

        ExploreBar {
            id: bar

            catalog: page.catalog
            full: page.full
            roomy: lower.width >= Look.rowsWidth * 2
            onFlipped: page.flip()
            onLowered: page.enter()
        }

        BrowseTrouble {
            id: failure

            width: Math.min(parent.width, Look.errorLargeWidth)
            visible: page.trouble && !App.cut
            catalog: page.catalog
            installer: page.installer
            onRepositories: applicationWindow().showPage(8)
        }

        Empty {
            id: none

            visible: page.catalog.loaded && page.catalog.repos.length === 0
            title: App.tr("No repositories")
            text: App.tr("The bundled examples were removed. Add them again, or add a repository with its address.")
            action: App.tr("Add the examples again")
            actionIcon: "arrow-counter-clockwise"
            onActed: catalog.examples()
        }

        CoverShelf {
            id: shelf

            width: parent.width + Look.margin
            visible: !page.trouble && !page.full && !none.visible
            label: App.tr("Explore")
            model: catalog.covers
            movingOf: index => catalog.motion(catalog.chosen[index])
            pendingOf: index => catalog.pending(catalog.chosen[index])
            onWanted: index => catalog.animate(catalog.chosen[index])
            currentIndex: page.at
            onCurrentIndexChanged: page.at = currentIndex
            onActivated: page.pkg && fixed.act()
            onAsked: (index, at) => menu.ask(at)
            Keys.onDownPressed: page.flip()
            actions: Item {
                readonly property bool shown: page.open && page.pkg !== null

                implicitWidth: shown ? Math.max(row.implicitWidth, Look.coverFocus + Look.e5 + aside.implicitWidth) : row.implicitWidth
                implicitHeight: row.implicitHeight

                BrowseRow {
                    id: row

                    pkg: page.pkg
                    catalog: page.catalog
                    installer: page.installer
                    open: page.open
                    onDetails: page.open = !page.open
                }

                BrowseDetails {
                    id: aside

                    x: Look.coverFocus + Look.e5
                    visible: parent.shown
                    pkg: page.pkg
                    catalog: page.catalog
                }
            }
        }

        CoverGrid {
            id: grid

            width: parent.width
            height: page.height - bar.height - fixedCard.implicitHeight - 2 * lower.spacing
            visible: page.full && !page.trouble
            label: App.tr("All the wallpapers")
            model: catalog.covers
            movingOf: index => catalog.motion(catalog.chosen[index])
            pendingOf: index => catalog.pending(catalog.chosen[index])
            onWanted: index => catalog.animate(catalog.chosen[index])
            currentIndex: page.at
            onCurrentIndexChanged: page.at = currentIndex
            onActivated: page.pkg && fixed.act()
            onAsked: (index, at) => menu.ask(at)
        }

        FixedCard {
            id: fixedCard

            width: parent.width
            visible: grid.visible
            title: page.pkg ? page.pkg.title : ""
            caption: page.pkg ? catalog.cover(page.pkg).caption : ""

            BrowseRow {
                id: fixed

                pkg: page.pkg
                catalog: page.catalog
                installer: page.installer
                folds: false
            }
        }
    }

    Publish {
        id: uploader
    }

    BrowseMenu {
        id: menu

        explore: page
        acts: fixed
    }
}
