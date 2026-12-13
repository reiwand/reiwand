import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

RowLayout {
    id: scope

    required property var bar
    required property var chips

    spacing: Look.e2

    Text {
        text: App.tr("Searching in")
        font.family: Look.textFont
        font.pixelSize: Look.tCount
        color: Look.mist
    }

    Text {
        text: scope.bar.names[scope.bar.word]
        font.family: Look.textFont
        font.pixelSize: Look.tCount
        font.weight: Font.DemiBold
        color: Look.frost
    }

    Flow {
        Layout.fillWidth: true
        Layout.leftMargin: Look.e2
        spacing: Look.e2

        Repeater {
            model: scope.chips.terms

            delegate: QQC2.Button {
                required property string modelData

                text: scope.chips.label(modelData)
                icon.name: "x"
                LayoutMirroring.enabled: true
                checked: true
                Accessible.name: App.tr("Remove %1", text)
                onClicked: scope.chips.drop(modelData)
            }
        }

        QQC2.Button {
            visible: scope.bar.chips !== "" || scope.bar.text !== ""
            flat: true
            text: App.tr("Clear the filters")
            onClicked: scope.bar.clear()
        }
    }

    Text {
        text: App.tr("%1 of %2", scope.bar.total, scope.bar.counts[scope.bar.word])
        font.family: Look.textFont
        font.pixelSize: Look.tCount
        color: Look.mist
    }
}
