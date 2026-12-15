import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

RowLayout {
    id: linked

    required property var page
    required property string pointer
    required property var source
    required property var fixed

    spacing: Look.e1

    QQC2.Button {
        objectName: "linkedBadge"
        icon.name: "link"
        text: App.tr("Linked")
        flat: true
        leftPadding: Look.e2
        rightPadding: Look.e2
        QQC2.ToolTip.text: App.tr("Follows %1", SceneWords.binding(linked.source))
        QQC2.ToolTip.visible: hovered
        onClicked: linked.page.editor.select(linked.pointer)

        background: Rectangle {
            radius: height / 2
            color: Qt.rgba(Kirigami.Theme.highlightColor.r, Kirigami.Theme.highlightColor.g, Kirigami.Theme.highlightColor.b, 0.2)
            border.color: Kirigami.Theme.highlightColor
            border.width: 1
        }
    }

    QQC2.Button {
        objectName: "unlink"
        icon.name: "remove-link"
        text: App.tr("Unlink")
        flat: true
        onClicked: linked.page.run("set", {
                "pointer": linked.pointer,
                "value": linked.fixed
            })
    }

    Item {
        Layout.fillWidth: true
    }
}
