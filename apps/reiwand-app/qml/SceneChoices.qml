import QtQuick
import QtQuick.Controls as QQC2

QQC2.ComboBox {
    id: combo

    required property var modelData

    signal edited(string key, var value)

    Accessible.name: combo.modelData.label
    model: combo.modelData.options
    textRole: "label"
    valueRole: "value"
    onActivated: combo.edited(combo.modelData.key, currentValue)

    Binding {
        target: combo
        property: "currentIndex"
        value: (combo.modelData.options ?? []).findIndex(option => option.value === combo.modelData.value)
        restoreMode: Binding.RestoreNone
    }

    delegate: ComboChoice {
        required property var modelData
        required property int index

        text: modelData.label
        icon.name: modelData.icon ?? ""
        highlighted: combo.highlightedIndex === index
        chosen: combo.currentIndex === index
    }
}
