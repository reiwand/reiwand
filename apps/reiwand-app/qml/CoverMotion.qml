import QtQuick
import io.github.reiwand.app

Item {
    id: motion

    property url moving
    property string liveUid
    property bool wanted
    property bool waiting
    property bool dimmed

    Moving {
        id: still

        anchors.fill: parent
        visible: motion.moving.toString() !== "" && status === AnimatedImage.Ready
        source: motion.moving
        playing: visible && motion.Window.visibility !== Window.Hidden
        opacity: motion.dimmed ? Look.coverDimmed : 1
    }

    LiveCover {
        id: stream

        anchors.fill: parent
        uid: motion.liveUid
        wanted: motion.wanted
        corner: Look.radius
    }

    Waiting {
        visible: motion.waiting || motion.wanted && stream.busy || motion.moving.toString() !== "" && still.status === AnimatedImage.Loading
    }
}
