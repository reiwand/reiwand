import QtQuick
import io.github.reiwand.app

ControlButton {
    id: control

    property bool muted: App.state.muted === true
    readonly property alias level: volume

    activeFocusOnTab: false
    lights: false
    text: App.tr("Volume")

    VolumeSlider {
        id: volume

        enabled: !control.off
        railWidth: Look.e8 + Look.e7
        muted: control.muted
        speaker: control.muted ? "speaker-slash" : "speaker-high"
        speakerText: control.muted ? App.tr("Unmute everything") : App.tr("Mute everything")
        name: App.tr("Overall volume")
        from: 0
        to: 1
        onSpeakerClicked: App.act("SetMuted", [!control.muted])
        onMoved: owner.set(volume.value)

        Binding on value {
            value: owner.value
            when: !volume.pressed
            restoreMode: Binding.RestoreNone
        }
    }

    ValueOwner {
        id: owner

        reported: App.state.volume ?? 0
        send: (value, done) => {
            App.act("SetVolume", [value], undefined, done, () => done());
            App.act("SetMuted", [false]);
        }
    }
}
