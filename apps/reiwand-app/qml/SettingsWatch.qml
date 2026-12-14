import QtQuick
import io.github.reiwand.app

Connections {
    required property var owner

    target: App.backend

    function onChanged(topic) {
        if (["library", "inputs", "playlists", "profiles", "lock"].includes(topic))
            owner.load();
    }
}
