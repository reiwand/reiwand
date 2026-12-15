import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

RowLayout {
    id: still

    required property var host
    readonly property string reason: host.flashing ? "flash" : ""

    function words(reason) {
        switch (reason) {
        case "flash":
            return App.tr("Still on its poster: it flashes, and flashing wallpapers are off.");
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

    QQC2.Button {
        visible: still.reason === "flash"
        flat: true
        text: App.tr("Allow")
        onClicked: App.act("SetOption", ["playback.allow_flashing", "true"])
    }
}
