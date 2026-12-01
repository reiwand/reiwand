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

    signal changed(string key, var value)
    signal removed

    function hex(rgb) {
        return "#" + rgb.map(c => Math.round(Math.max(0, Math.min(1, c)) * 255).toString(16).padStart(2, "0")).join("");
    }

    function rgb(text) {
        const found = /^#?([0-9a-f]{6})$/i.exec(String(text).trim());
        return found ? [0, 2, 4].map(k => Math.round(parseInt(found[1].substr(k, 2), 16) / 255 * 1000) / 1000) : null;
    }

    function pair(key, k, v) {
        const both = line.row[key].slice();
        both[k] = v;
        line.changed(key, both);
    }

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

    GridLayout {
        visible: line.more
        columns: 3

        QQC2.Label {
            text: App.tr("Offset (px)")
        }

        SceneBirthNumber {
            value: line.row.offset[0]
            Accessible.name: App.tr("Offset across (px)")
            onPicked: v => line.pair("offset", 0, v)
        }

        SceneBirthNumber {
            value: line.row.offset[1]
            Accessible.name: App.tr("Offset up and down (px)")
            onPicked: v => line.pair("offset", 1, v)
        }

        QQC2.Label {
            text: App.tr("Velocity (px/s)")
        }

        SceneBirthNumber {
            value: line.row.velocity[0]
            Accessible.name: App.tr("Velocity across (px/s)")
            onPicked: v => line.pair("velocity", 0, v)
        }

        SceneBirthNumber {
            value: line.row.velocity[1]
            Accessible.name: App.tr("Velocity up and down (px/s)")
            onPicked: v => line.pair("velocity", 1, v)
        }

        QQC2.Label {
            text: App.tr("Turn and spin (°, °/s)")
        }

        SceneBirthNumber {
            value: line.row.rotation
            low: -3600
            high: 3600
            Accessible.name: App.tr("Turn (°)")
            onPicked: v => line.changed("rotation", v)
        }

        SceneBirthNumber {
            value: line.row.spin
            low: -1e5
            high: 1e5
            Accessible.name: App.tr("Spin (°/s)")
            onPicked: v => line.changed("spin", v)
        }

        QQC2.Label {
            text: App.tr("Frame, color and random")
        }

        SceneBirthNumber {
            value: line.row.frame
            low: 0
            high: 4096
            Accessible.name: App.tr("Frame")
            onPicked: v => line.changed("frame", v)
        }

        RowLayout {
            QQC2.TextField {
                objectName: "birthColor"
                text: line.hex(line.row.color)
                Accessible.name: App.tr("Color")
                onEditingFinished: {
                    const c = line.rgb(text);
                    if (c)
                        line.changed("color", c);
                    else
                        text = line.hex(line.row.color);
                }
            }

            SceneBirthNumber {
                value: line.row.random
                low: 0
                high: 0.999
                Accessible.name: App.tr("Random number")
                onPicked: v => line.changed("random", v)
            }
        }
    }
}
