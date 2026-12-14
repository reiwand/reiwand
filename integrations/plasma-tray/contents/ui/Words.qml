import QtQuick
import "../look"

Text {
    property bool title: false
    property bool soft: false
    property int lines: 1

    color: soft ? Look.mist : Look.frost
    font.family: title ? Look.titleFont : Look.textFont
    font.pixelSize: Look.tBody
    font.weight: title ? Font.Bold : Font.Normal
    textFormat: Text.PlainText
    wrapMode: lines > 1 ? Text.Wrap : Text.NoWrap
    maximumLineCount: lines > 1 ? lines : 2147483647
    elide: wrapMode === Text.NoWrap || lines > 1 ? Text.ElideRight : Text.ElideNone
}
