import QtQuick
import QtQuick.Layouts
import "../look"

RowLayout {
    id: foot

    required property var daemon

    spacing: Look.e2

    Words {
        Layout.fillWidth: true
        visible: !foot.daemon.hasApp
        text: i18n("The other settings: in Settings… or with reiwand-ctl")
        soft: true
        font.pixelSize: Look.tFoot
        wrapMode: Text.Wrap
    }
}
