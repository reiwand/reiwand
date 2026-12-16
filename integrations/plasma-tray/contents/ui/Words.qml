import QtQuick
import "../look"

Text {
    id: words

    property bool title: false
    property bool soft: false
    property int lines: 1
    readonly property real reserved: Math.ceil(contentHeight / Math.max(1, lineCount) * lines)

    color: soft ? Look.mist : Look.frost
    font.family: title ? Look.titleFont : Look.textFont
    font.pixelSize: Look.tBody
    font.weight: title ? Font.Bold : Font.Normal
    textFormat: Text.PlainText
    wrapMode: lines > 1 ? Text.Wrap : Text.NoWrap
    maximumLineCount: lines > 1 ? lines : 2147483647
    verticalAlignment: Text.AlignTop
    elide: wrapMode === Text.NoWrap || lines > 1 ? Text.ElideRight : Text.ElideNone
}
