import QtQuick
import io.github.reiwand.app

// The volume of a screen whose wallpaper has sound, with its mute: it sends what is chosen a moment after
// the pointer stops, and the state coming back does not move it while it is held or while what it sent is
// on its way.
VolumeSlider {
    id: loudness

    required property var host

    visible: host.sound !== ""
    speaker: host.muted ? "audio-volume-muted" : "audio-volume-high"
    speakerText: host.muted ? host.daemon.tr("Unmute") : host.daemon.tr("Mute")
    speakerTip: host.sound === "elsewhere" ? host.daemon.tr("Another screen plays the sound of this scene") : speakerText
    from: 0
    to: 1
    onSpeakerClicked: host.daemon.act("SetMuted", [!host.muted])
    onMoved: debounce.restart()

    Binding on value {
        value: loudness.host.daemon.state?.volume
        when: !loudness.pressed && !debounce.running && !settle.running
        restoreMode: Binding.RestoreNone
    }

    Timer {
        id: debounce

        interval: 200
        onTriggered: {
            loudness.host.daemon.act("SetVolume", [loudness.value]);
            loudness.host.daemon.act("SetMuted", [false]);
            settle.restart();
        }
    }

    Timer {
        id: settle

        interval: 600
    }
}
