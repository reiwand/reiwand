import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.ScrollView {
    id: level

    required property var playlist
    readonly property alias rules: rules
    readonly property alias rows: rows

    signal departed

    function enter() {
        const first = item => !item.visible ? null : item.lit !== undefined ? item : Array.from(item.children).map(first).find(found => found) ?? null;
        first(rows)?.forceActiveFocus(Qt.TabFocusReason);
    }

    onVisibleChanged: visible ? Qt.callLater(() => level && level.enter()) : Qt.callLater(() => level && level.departed())
    contentWidth: availableWidth

    ListRows {
        id: rows

        PlaylistRules {
            id: rules

            width: parent.width
            keys: ["at"]
            playlist: level.playlist
        }
    }
}
