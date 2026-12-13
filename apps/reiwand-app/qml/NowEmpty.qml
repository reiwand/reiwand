import QtQuick
import io.github.reiwand.app

Text {
    property int stocked: -1

    topPadding: Look.e3
    width: Math.min(implicitWidth, Look.coverFocus * 2)
    wrapMode: Text.WordWrap
    horizontalAlignment: Text.AlignRight
    text: stocked > 0 ? App.tr("Choose one in your library to put it on your desktop.") : App.tr("Choose where to start: the first thing that enters your library becomes your wallpaper.")
    font.family: Look.textFont
    font.pixelSize: Look.tName
    color: Look.mist
}
