import QtQuick
import io.github.reiwand.app

Column {
    id: groups

    required property var block
    property var playlist: block.none ? null : block.playlist
    readonly property real room: block.room
    readonly property alias controls: controls
    readonly property alias playback: playback
    readonly property alias list: list

    spacing: Look.e3
    visible: !block.none

    NowPlaylist {
        id: list

        anchors.right: parent.right
        screen: groups.block.screen
        playlist: groups.playlist
    }

    NowPlayback {
        id: playback

        anchors.right: parent.right
        screen: groups.block.screen
        info: groups.block.info
        playlist: groups.playlist
    }

    NowControls {
        id: controls

        anchors.right: parent.right
        visible: !groups.block.compact || groups.block.keeps
        screen: groups.block.screen
        info: groups.block.info
        item: groups.block.item
        page: groups.block.page
        favorite: groups.block.details.favorite === true
    }
}
