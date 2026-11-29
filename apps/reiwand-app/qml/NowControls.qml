import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ControlButtons {
    id: bar

    required property string screen
    required property var info
    required property string item
    property var page: null
    property bool favorite: false
    readonly property bool paused: App.state.paused === true
    readonly property bool muted: App.state.muted === true
    readonly property var fits: App.schema.fits ?? []
    readonly property alias pause: pause
    readonly property alias options: options

    label: App.tr("What is on your desktop")

    function open() {
        const uid = item;
        if (page?.showsOptions === true)
            return page.open(uid);
        const host = applicationWindow();
        host.reach(0);
        host.pageStack.currentItem?.open(uid);
    }

    ControlButton {
        id: pause

        first: true
        icon: bar.paused ? "play-fill" : "pause-fill"
        text: bar.paused ? App.tr("Resume") : App.tr("Pause")
        onClicked: App.act("SetPaused", [!bar.paused])
    }

    ControlButton {
        visible: (bar.info.sound ?? "") !== ""
        activeFocusOnTab: false
        text: App.tr("Volume")

        VolumeSlider {
            id: volume

            railWidth: Look.e8 + Look.e7
            speaker: bar.muted ? "speaker-slash" : "speaker-high"
            speakerText: App.tr("Mute everything")
            name: App.tr("Overall volume")
            from: 0
            to: 1
            onSpeakerClicked: App.act("SetMuted", [!bar.muted])
            onMoved: debounce.restart()

            // While it is held, or what it sent is still on its way back, a state that comes in does not
            // move it under the pointer.
            Binding on value {
                value: App.state.volume ?? 0
                when: !volume.pressed && !debounce.running && !settle.running
                restoreMode: Binding.RestoreNone
            }
        }
    }

    ControlButton {
        visible: bar.item !== ""
        icon: bar.favorite ? "heart-fill" : "heart"
        active: bar.favorite
        text: App.tr("Favorite")
        onClicked: App.act("SetFavorite", [[bar.item], !bar.favorite], "Library1", () => bar && (bar.favorite = !bar.favorite, bar.favorite && applicationWindow().favorited(1)))
    }

    ControlButton {
        id: fit

        icon: "frame-corners"
        text: App.tr("Fit setting")
        onClicked: fitMenu.open()
    }

    ControlButton {
        id: filter

        icon: "sliders-horizontal"
        active: !!bar.info.filter
        text: App.tr("Filter")
        onClicked: filterPanel.open()
    }

    ControlButton {
        id: options

        visible: bar.item !== "" && bar.page?.showsOptions !== false
        icon: "caret-right"
        trailing: true
        text: App.tr("Options")
        onClicked: bar.open()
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

    OptionMenu {
        id: fitMenu

        opener: fit
        title: App.tr("Fit setting")
        options: bar.fits.map(name => ({
                    "text": App.value(name)
                }))
        current: Math.max(0, bar.fits.indexOf(bar.info.fit))
        onChosen: index => {
            close();
            App.act("SetWallpaper", ["", bar.screen, bar.fits[index]]);
        }
    }

    SmallPanel {
        id: filterPanel

        opener: filter
        title: App.tr("Filter")

        OutputFilter {
            width: parent.width
            host: ({
                    "daemon": App,
                    "name": bar.screen,
                    "info": bar.info
                })
        }
    }
}
