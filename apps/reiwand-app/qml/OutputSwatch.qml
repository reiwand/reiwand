import QtQuick
import io.github.reiwand.app

Rectangle {
    id: swatch

    required property Item row
    required property color shade

    TextMetrics {
        id: words

        font.family: Look.textFont
        font.pixelSize: Look.tValue
        font.weight: swatch.row.lit && !swatch.row.off ? Font.Bold : Font.Medium
        text: swatch.row.value
    }

    height: Math.round(Look.tValue * 0.9)
    width: Math.round(height * 1.6)
    radius: Look.radiusSmall
    x: swatch.row.width - Look.rowEnd - Look.icon - Look.valueGap - words.advanceWidth - Look.e2 - width
    y: Math.round((swatch.row.base - height) / 2)
    visible: swatch.row.value !== ""
    color: shade
    border.width: 1
    border.color: swatch.row.lit ? Look.nightLine : Look.mistLow
    Accessible.ignored: true
}
