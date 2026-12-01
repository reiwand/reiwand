import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: line

    required property var row
    required property int index
    property bool more: false
    property bool deep: false

    signal changed(string key, var value)
    signal removed

    RowLayout {
        SceneBirthNumber {
            objectName: "birthTime"
            value: line.row.time
            low: 0
            high: 86400
            Accessible.name: App.tr("Time (s)")
            onPicked: v => line.changed("time", v)
        }

        QQC2.SpinBox {
            objectName: "birthCount"
            Layout.preferredWidth: Kirigami.Units.gridUnit * 8
            from: 1
            to: 16384
            editable: true
            value: line.row.count
            Accessible.name: App.tr("How many")
            onValueModified: line.changed("count", value)
        }

        SceneBirthNumber {
            value: line.row.size
            low: 0
            high: 4096
            Accessible.name: App.tr("Size (px)")
            onPicked: v => line.changed("size", v)
        }

        SceneBirthNumber {
            value: line.row.life
            low: 0.001
            high: 600
            Accessible.name: App.tr("Life (s)")
            onPicked: v => line.changed("life", v)
        }

        SceneBirthNumber {
            value: line.row.alpha
            low: 0
            high: 1
            Accessible.name: App.tr("Opacity")
            onPicked: v => line.changed("alpha", v)
        }

        QQC2.ToolButton {
            objectName: "birthMore"
            text: App.tr("More")
            checkable: true
            checked: line.more
            onToggled: line.more = checked
        }

        QQC2.ToolButton {
            objectName: "birthRemove"
            icon.name: "edit-delete"
            text: App.tr("Remove the group")
            display: QQC2.AbstractButton.IconOnly
            onClicked: line.removed()
        }
    }

    SceneSwarmBirthMore {
        visible: line.more
        row: line.row
        deep: line.deep
        onChanged: (key, value) => line.changed(key, value)
    }
}
