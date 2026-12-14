import QtQuick
import QtQuick.Controls.impl
import io.github.reiwand.app

IconImage {
    id: caret

    required property Item box
    required property string glyph
    property int by: 0

    name: glyph
    sourceSize: Qt.size(Look.icon, Look.icon)
    color: box.quiet

    TapHandler {
        enabled: caret.by !== 0
        onTapped: {
            caret.box.row.forceActiveFocus(Qt.MouseFocusReason);
            caret.box.row.step(caret.by);
        }
    }
}
