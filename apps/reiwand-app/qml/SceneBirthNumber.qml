import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

QQC2.TextField {
    id: field

    property real value: 0
    property real low: -1e9
    property real high: 1e9

    signal picked(real value)

    function read(text) {
        const n = parseFloat(String(text).trim().replace(",", "."));
        return isFinite(n) && n >= low && n <= high ? n : null;
    }

    implicitWidth: Kirigami.Units.gridUnit * 5
    text: String(Math.round(value * 1000) / 1000)
    inputMethodHints: Qt.ImhFormattedNumbersOnly
    onEditingFinished: {
        const n = read(text);
        if (n === null)
            text = String(Math.round(value * 1000) / 1000);
        else if (n !== value)
            picked(n);
    }
}
