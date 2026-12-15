import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Item {
    id: frame

    required property var page
    required property real sideBottom
    required property bool none
    readonly property bool full: !!(page && page.full)
    readonly property bool owned: !!(page && page.now)
    readonly property alias seat: seat
    readonly property alias nowBlock: nowBlock
    readonly property real bandLow: page && page.full !== true && page.bandLow > 0 ? page.bandLow : 0
    readonly property real upperLow: bandLow > 0 && page.upperHeight > 0 ? page.upperHeight : 0
    readonly property real bandBottom: height - Look.marginBottom
    readonly property real bandTop: Math.max(sideBottom, bandBottom - (bandLow > 0 && page && page.bandHigh > 0 ? page.bandHigh : bandBottom))
    readonly property bool fits: bandLow > 0 && bandBottom - bandTop >= bandLow && bandTop - Look.e3 - column.y >= upperLow
    property bool banded: false
    property real placedFor: 0
    property real need: 0
    property real known: 0
    property var needs: ({})
    readonly property string needKey: page ? page.title ?? "" : ""
    readonly property bool tight: height < known
    readonly property real stacked: upperLow > 0 ? upperLow + Look.e4 : 0
    readonly property rect band: banded ? Qt.rect(Look.margin, bandTop, width - 2 * Look.margin, bandBottom - bandTop) : Qt.rect(column.x, column.y + stacked, column.width, Math.max(0, column.height - stacked))
    readonly property rect upper: banded ? Qt.rect(column.x, bandTop - Look.e3 - upperLow, column.width, upperLow) : Qt.rect(column.x, column.y, column.width, upperLow)
    readonly property point noticeAt: Qt.point(width - Look.margin, (tools.actions.length > 0 ? tools.y + tools.height : now.visible ? now.y + now.height : Look.marginTop) + Look.e3)
    readonly property point hintsAt: Qt.point(width - Look.margin, height - Look.marginBottom)

    signal escaped

    function measure() {
        const top = column.y + Look.e3 + upperLow;
        if (bandLow > 0 && Look.tier === "normal" && !fits)
            need = (sideBottom >= top ? sideBottom + bandLow : top + (page.bandHigh > 0 ? Math.max(page.bandHigh, bandLow) : Infinity)) + Look.marginBottom;
    }

    function place(grow) {
        placedFor = bandLow;
        if (grow || !fits)
            banded = fits;
    }

    function resized() {
        Qt.callLater(frame.measure);
        place(true);
        regrow.restart();
    }

    Keys.onEscapePressed: frame.escaped()
    Component.onCompleted: resized()
    onWidthChanged: resized()
    onHeightChanged: resized()
    onSideBottomChanged: resized()
    onNeedChanged: {
        if (needKey !== "" && need > 0)
            known = Math.max(known, needs[needKey] = need);
    }
    onPageChanged: {
        if (page)
            need = needs[needKey] ?? 0;
        resized();
    }
    onBandLowChanged: {
        if (bandLow <= 0)
            need = 0;
        if (banded || placedFor !== 0)
            settle.restart();
        else
            resized();
    }

    Timer {
        id: settle

        interval: Look.pace * 2
        onTriggered: frame.place(true)
    }

    Timer {
        id: regrow

        interval: Look.pace * 2
        onTriggered: {
            frame.measure();
            frame.place(true);
        }
    }

    TitleVeils {
        id: veils

        host: frame
        lead: now
    }

    Column {
        id: now

        z: 1
        visible: !frame.full
        anchors.top: parent.top
        anchors.right: parent.right
        anchors.topMargin: Look.marginTop
        anchors.rightMargin: Look.margin
        spacing: Look.e3

        TitleOwned {
            frame: frame
        }

        Now {
            id: nowBlock

            anchors.right: parent.right
            visible: !frame.owned && frame.page?.tellsService !== true
            page: frame.page
            room: column.width
            none: frame.none
            compact: frame.upperLow > 0 || Look.tier === "short" || Look.compact && frame.width < 1100
        }

        Rectangle {
            anchors.right: parent.right
            visible: frame.none
            width: example.implicitWidth + Look.e3 * 2
            height: example.implicitHeight + Look.e2 * 2
            radius: Look.radiusSmall
            color: Qt.rgba(Look.night.r, Look.night.g, Look.night.b, 0.82)

            RowLayout {
                id: example

                anchors.centerIn: parent
                spacing: Look.e2

                Kirigami.Icon {
                    Layout.preferredWidth: Look.e4
                    Layout.preferredHeight: Look.e4
                    source: "info"
                    color: Look.mist
                }

                Text {
                    text: App.tr("Example picture: “%1”, one of the bundled scenes", App.tr("Snowfall"))
                    color: Look.mist
                    font.family: Look.textFont
                    font.pixelSize: Look.tFoot
                }
            }
        }
    }

    Kirigami.ActionToolBar {
        id: tools

        x: column.x
        y: frame.full ? Look.marginTop : now.y + now.height + Look.e5
        width: column.width
        alignment: Qt.AlignRight
        actions: frame.page?.actions ?? []
    }

    Item {
        id: column

        x: Look.margin + Look.menuWidth
        y: tools.actions.length > 0 ? tools.y + tools.height + Look.e3 : tools.y
        width: frame.width - x - Look.margin
        height: frame.height - y - Look.marginBottom - Look.shortcutsHeight - Look.e4
        onYChanged: frame.resized()
    }

    Item {
        id: seat

        x: frame.bandLow > 0 ? 0 : column.x
        y: frame.bandLow > 0 ? 0 : column.y
        width: frame.bandLow > 0 ? frame.width : column.width
        height: frame.bandLow > 0 ? frame.height : column.height
    }

    Binding {
        target: frame.page
        property: "band"
        value: frame.band
        when: frame.bandLow > 0
    }

    Binding {
        target: frame.page
        property: "upper"
        value: frame.upper
        when: frame.bandLow > 0
    }
}
