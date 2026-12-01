import QtQuick
import QtQuick.Controls as QQC2

QQC2.BusyIndicator {
    anchors.centerIn: parent
    width: Math.max(24, Math.round(Math.min(parent.width, parent.height) / 4))
    height: width
    running: visible
}
