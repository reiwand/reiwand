import QtQuick

QtObject {
    required property var daemon
    readonly property var of: ({
            "audio": daemon.tr("Sound"),
            "pointer": daemon.tr("Pointer"),
            "clicks": daemon.tr("Clicks"),
            "media": daemon.tr("Media playing"),
            "network": daemon.tr("Network"),
            "media_network": daemon.tr("Media playing, with network"),
            "audio_network": daemon.tr("Sound, with network"),
            "rgb": daemon.tr("RGB lighting")
        })
}
