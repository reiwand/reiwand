import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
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
    spacing: Look.e2
    onItemChanged: load()
    Component.onCompleted: load()

    Connections {
        target: picker.daemon.backend

        function onChanged(topic) {
            if (topic === "library")
                picker.load();
        }
    }

    ListRow {
        Layout.fillWidth: true
        kind: "switch"
        text: picker.daemon.tr("Sound of this wallpaper")
        note: picker.daemon.tr("The global mute still wins")
        checked: !picker.silenced
        onToggled: {
            picker.save(checked ? "false" : "true", "");
            checked = Qt.binding(() => !picker.silenced);
        }
    }

    ListRow {
        id: level

        Layout.fillWidth: true
        kind: "slider"
        volume: true
        off: picker.silenced
        text: picker.daemon.tr("Volume of this wallpaper")
        note: picker.silenced ? picker.daemon.tr("Sound is off for this wallpaper") : ""
        number: Math.round(at) + " %"
        from: 0
        to: 100
        stepSize: 5
        onMoved: value => owner.set(Math.round(value))

        Binding {
            target: level
            property: "at"
            value: owner.value
            restoreMode: Binding.RestoreNone
        }
    }

    ValueOwner {
        id: owner

        reported: picker.own.sound_volume ?? 100
        tolerance: 0.5
        send: (value, done) => picker.daemon.act("SetSound", [[picker.item], "", String(value)], "Library1", done, () => done())
    }
}
