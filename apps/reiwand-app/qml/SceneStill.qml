import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

RowLayout {
    id: still

    required property var host
    readonly property string reason: host.flashing ? "flash" : ""

    function words(reason) {
        switch (reason) {
        case "flash":
            return App.tr("Still on its poster: it flashes, and flashing wallpapers are off in Settings › Playback.");
        }
        return "";
    }

    visible: reason !== ""
    spacing: Look.e3

    Note {
        Layout.fillWidth: true
        fitWidth: width
        text: still.words(still.reason)
        tone: "amber"
    }
}
