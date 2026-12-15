import QtQuick
import QtQuick.Controls.impl
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

QQC2.ItemDelegate {
    id: choice

    property bool chosen: false

    width: ListView.view?.width ?? implicitWidth
    font.weight: chosen ? Font.DemiBold : Font.Normal

    contentItem: RowLayout {
        spacing: Look.e2

        Kirigami.Icon {
            visible: choice.icon.name !== ""
            source: choice.icon.name
            implicitWidth: Kirigami.Units.iconSizes.small
            implicitHeight: implicitWidth
        }

        QQC2.Label {
            Layout.fillWidth: true
            text: choice.text
            font: choice.font
            color: choice.highlighted ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor
            textFormat: Text.PlainText
            elide: Text.ElideRight
        }

        IconImage {
            visible: choice.chosen
            name: "check-bold"
            sourceSize: Qt.size(Look.icon, Look.icon)
            color: choice.highlighted ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor
            Accessible.ignored: true
        }
    }
}
