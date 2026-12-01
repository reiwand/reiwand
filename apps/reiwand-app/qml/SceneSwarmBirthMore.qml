import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

GridLayout {
    id: more

    required property var row
    required property bool deep

    signal changed(string key, var value)

    function hex(rgb) {
        return "#" + rgb.map(c => Math.round(Math.max(0, Math.min(1, c)) * 255).toString(16).padStart(2, "0")).join("");
    }

    function rgb(text) {
        const found = /^#?([0-9a-f]{6})$/i.exec(String(text).trim());
        return found ? [0, 2, 4].map(k => Math.round(parseInt(found[1].substr(k, 2), 16) / 255 * 1000) / 1000) : null;
    }

    function pair(key, k, v) {
        const both = more.row[key].slice();
        both[k] = v;
        more.changed(key, both);
    }

    columns: 3

    QQC2.Label {
        text: App.tr("Offset (px)")
    }

    SceneBirthNumber {
        value: more.row.offset[0]
        Accessible.name: App.tr("Offset across (px)")
        onPicked: v => more.pair("offset", 0, v)
    }

    SceneBirthNumber {
        value: more.row.offset[1]
        Accessible.name: App.tr("Offset up and down (px)")
        onPicked: v => more.pair("offset", 1, v)
    }

    QQC2.Label {
        text: App.tr("Velocity (px/s)")
    }

    SceneBirthNumber {
        value: more.row.velocity[0]
        Accessible.name: App.tr("Velocity across (px/s)")
        onPicked: v => more.pair("velocity", 0, v)
    }

    SceneBirthNumber {
        value: more.row.velocity[1]
        Accessible.name: App.tr("Velocity up and down (px/s)")
        onPicked: v => more.pair("velocity", 1, v)
    }

    QQC2.Label {
        text: App.tr("Turn and spin (°, °/s)")
    }

    SceneBirthNumber {
        value: more.row.rotation
        low: -3600
        high: 3600
        Accessible.name: App.tr("Turn (°)")
        onPicked: v => more.changed("rotation", v)
    }

    SceneBirthNumber {
        value: more.row.spin
        low: -1e5
        high: 1e5
        Accessible.name: App.tr("Spin (°/s)")
        onPicked: v => more.changed("spin", v)
    }

    QQC2.Label {
        text: App.tr("Frame, color and random")
    }

    SceneBirthNumber {
        value: more.row.frame
        low: 0
        high: 4096
        Accessible.name: App.tr("Frame")
        onPicked: v => more.changed("frame", v)
    }

    RowLayout {
        QQC2.TextField {
            objectName: "birthColor"
            text: more.hex(more.row.color)
            Accessible.name: App.tr("Color")
            onEditingFinished: {
                const c = more.rgb(text);
                if (c)
                    more.changed("color", c);
                else
                    text = more.hex(more.row.color);
            }
        }

        SceneBirthNumber {
            value: more.row.random
            low: 0
            high: 0.999
            Accessible.name: App.tr("Random number")
            onPicked: v => more.changed("random", v)
        }
    }

    QQC2.Label {
        text: App.tr("Depth and depth speed (px, px/s)")
    }

    SceneBirthNumber {
        objectName: "birthDepth"
        enabled: more.deep
        value: more.row.depth
        low: -1e5
        high: 1e5
        Accessible.name: App.tr("Depth (px)")
        onPicked: v => more.changed("depth", v)
    }

    SceneBirthNumber {
        objectName: "birthDepthSpeed"
        enabled: more.deep
        value: more.row.depth_speed
        low: -1e5
        high: 1e5
        Accessible.name: App.tr("Depth speed (px/s)")
        onPicked: v => more.changed("depth_speed", v)
    }

    QQC2.Label {
        Layout.columnSpan: 3
        Layout.fillWidth: true
        visible: !more.deep
        wrapMode: Text.Wrap
        color: Kirigami.Theme.disabledTextColor
        text: App.tr("Depth needs Perspective, under Look.")
    }
}
