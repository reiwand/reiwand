import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2

RowLayout {
    id: pair

    property string label
    property alias value: box.value
    property alias from: box.from
    property alias to: box.to
    property string zero

    QQC2.Label {
        text: pair.label
    }

    QQC2.SpinBox {
        id: box

        editable: true
        textFromValue: (value, locale) => value === 0 && pair.zero !== "" ? pair.zero : Number(value).toLocaleString(locale, "f", 0)
        valueFromText: (text, locale) => text === pair.zero ? 0 : Number.fromLocaleString(locale, text)
    }
}
