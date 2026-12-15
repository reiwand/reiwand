import QtQuick
import io.github.reiwand.app

Column {
    id: asks

    property var inputs: ({})
    property real room: 0
    readonly property var all: Permissions.all(inputs)
    readonly property alias lines: lines

    spacing: Look.e3
    visible: all.length > 0

    Repeater {
        id: lines

        model: asks.all

        delegate: NowAskLine {
            required property var modelData

            anchors.right: parent ? parent.right : undefined
            ask: modelData
            room: asks.room
            onAnswered: (allow, deny) => {
                if (deny.length > 0)
                    applicationWindow().showPassiveNotification(App.tr("“%1” plays without what you left out.", name), "long", App.tr("Allow"), () => App.act("Decide", [scene, key, allow.concat(deny), []], "Inputs1"));
            }
        }
    }
}
