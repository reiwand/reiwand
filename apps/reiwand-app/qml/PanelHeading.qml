import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.Label {
    property int level: 1

    font.pixelSize: Look.desk ? Look.tSection : level <= 2 ? Look.tRow : Look.tName
    font.weight: Font.DemiBold
    Accessible.role: Accessible.Heading
}
