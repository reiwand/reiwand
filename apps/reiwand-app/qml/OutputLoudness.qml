import QtQuick
import io.github.reiwand.app

VolumeSlider {
    id: loudness

    required property var host

    visible: host.sound !== ""
    muted: host.muted
    speaker: host.muted ? "audio-volume-muted" : "audio-volume-high"
    speakerText: host.muted ? host.daemon.tr("Unmute") : host.daemon.tr("Mute")
    speakerTip: host.sound === "elsewhere" ? host.daemon.tr("Another screen plays the sound of this scene") : speakerText
    from: 0
    to: 1
    onSpeakerClicked: host.daemon.act("SetMuted", [!host.muted])
    onMoved: owner.set(loudness.value)

    Binding on value {
        value: owner.value
        when: !loudness.pressed
        restoreMode: Binding.RestoreNone
    }

    ValueOwner {
        id: owner

        reported: loudness.host.daemon.state?.volume ?? 0
        send: (value, done) => {
            loudness.host.daemon.act("SetVolume", [value], undefined, done, () => done());
            loudness.host.daemon.act("SetMuted", [false]);
        }
    }
}
