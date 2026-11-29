import QtQuick
import io.github.reiwand.app

ControlButton {
    id: control

    readonly property bool muted: App.state.muted === true

    activeFocusOnTab: false
    text: App.tr("Volume")

    VolumeSlider {
        id: volume

        railWidth: Look.e8 + Look.e7
        speaker: control.muted ? "speaker-slash" : "speaker-high"
        speakerText: App.tr("Mute everything")
        name: App.tr("Overall volume")
        from: 0
        to: 1
        onSpeakerClicked: App.act("SetMuted", [!control.muted])
        onMoved: debounce.restart()

        Binding on value {
            value: App.state.volume ?? 0
            when: !volume.pressed && !debounce.running && !settle.running
            restoreMode: Binding.RestoreNone
        }
    }

    Timer {
        id: settle

        interval: 600
    }

    Timer {
        id: debounce

        interval: 200
        onTriggered: {
            App.act("SetVolume", [volume.value]);
            App.act("SetMuted", [false]);
            settle.restart();
        }
    }
}
