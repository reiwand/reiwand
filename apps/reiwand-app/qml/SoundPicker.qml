import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

RowLayout {
    id: picker

    required property var daemon
    property string item: ""
    property var own: ({})
    readonly property bool silenced: own.sound_muted === true

    function load() {
        if (!item) {
            own = {};
            return;
        }
        const wanted = item;
        picker.daemon.query("GetItem", [wanted], "Library1", reply => picker && picker.item === wanted && (picker.own = reply.item));
    }

    function save(muted, volume) {
        picker.daemon.act("SetSound", [[item], muted, volume], "Library1");
    }

    visible: item !== ""
    onItemChanged: load()
    Component.onCompleted: load()

    Connections {
        target: picker.daemon.backend

        function onChanged(topic) {
            if (topic === "library")
                picker.load();
        }
    }

    QQC2.Switch {
        text: picker.daemon.tr("Sound of this wallpaper")
        checked: !picker.silenced
        QQC2.ToolTip.text: picker.daemon.tr("Silences or plays this wallpaper wherever it is shown, with its own volume. The global mute stays the master: while it is on, nothing plays.")
        QQC2.ToolTip.visible: hovered
        onToggled: picker.save(checked ? "false" : "true", "")
    }

    VolumeSlider {
        id: level

        enabled: !picker.silenced
        from: 0
        to: 100
        stepSize: 5
        name: picker.daemon.tr("Volume of this wallpaper")
        onMoved: owner.set(Math.round(level.value))

        Binding on value {
            value: owner.value
            when: !level.pressed
            restoreMode: Binding.RestoreNone
        }
    }

    ValueOwner {
        id: owner

        reported: picker.own.sound_volume ?? 100
        tolerance: 0.5
        send: (value, done) => picker.daemon.act("SetSound", [[picker.item], "", String(value)], "Library1", done, () => done())
    }

    QQC2.Label {
        text: Math.round(level.value) + " %"
    }
}
