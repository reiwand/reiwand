import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Rectangle {
    id: look

    required property var page

    color: Look.night
    clip: true

    QQC2.ScrollView {
        id: scroll

        anchors.fill: parent
        anchors.margins: Look.e3 - Look.ringRoom
        contentWidth: availableWidth
        contentHeight: shown.implicitHeight + 2 * Look.ringRoom

        ScenePreviewPanel {
            id: shown

            x: Look.ringRoom
            y: Look.ringRoom
            width: scroll.availableWidth - 2 * Look.ringRoom
            page: look.page
        }
    }
}
