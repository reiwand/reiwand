import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2

RowLayout {
    id: hint

    required property var host
    property bool offered: false

    Layout.fillWidth: true
    visible: host.daemon.state?.plasma === true && host.info.blank === true
    spacing: 8

    QQC2.Label {
        Layout.fillWidth: true
        text: hint.host.daemon.tr("Plasma shows the background color here.")
        wrapMode: Text.Wrap
    }

    QQC2.Button {
        visible: !hint.offered
        flat: true
        text: hint.host.daemon.tr("Use Plasma's own wallpaper")
        onClicked: hint.host.daemon.act("HandBackToPlasma", [])
    }
}
