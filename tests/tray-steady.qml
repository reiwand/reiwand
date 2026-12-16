import QtQuick
import QtTest
import QtQuick.Layouts
import "plasmoid/contents/ui"

Item {
    function i18n(text, ...values) {
        return values.reduce((done, value, at) => done.replace("%" + (at + 1), value), text);
    }

    width: 400
    height: 560

    Rows {
        id: rows

        width: 400
        names: ["X-1"]
        daemon: QtObject {
            property var current: ({
                    "outputs": {
                        "X-1": {
                            "image": "/p/a.png"
                        }
                    }
                })
            property var inputs: ({})

            signal updated(string topic, var ids)

            function tr(text) {
                return text;
            }

            function screen(name) {
                return name;
            }

            function query() {}

            function act() {}

            function url(path) {
                return path;
            }
        }

        Item {
            id: marker

            Layout.fillWidth: true
            Layout.preferredHeight: 10
        }
    }

    Head {
        id: head

        function i18n(text, ...values) {
            return values.reduce((done, value, at) => done.replace("%" + (at + 1), value), text);
        }

        y: 480
        width: 400
        next: "X-1"
        daemon: QtObject {
            property string pollError: ""
            property var current: ({
                    "volume": 0.5,
                    "outputs": {
                        "X-1": {
                            "kind": "image"
                        }
                    }
                })

            function act() {}
        }
    }

    TestCase {
        function find(item, test) {
            return test(item) ? item : Array.from(item.data ?? []).map(child => find(child, test)).find(found => found) ?? null;
        }

        function test_controls_stay_put_when_the_wallpaper_changes() {
            const shown = name => ({
                    "outputs": {
                        "X-1": name
                    }
                });
            wait(50);
            const at = marker.mapToItem(rows, 0, 0).y;
            rows.daemon.current = shown({
                "image": "/p/" + "a very long name of a wallpaper that never fits on one line of the tray at all.png",
                "particles": "cpu",
                "playlist": {
                    "name": "Calm",
                    "position": 0,
                    "count": 3
                }
            });
            wait(50);
            compare(marker.mapToItem(rows, 0, 0).y, at, "the controls moved with a longer title, a list or a note");
            verify(find(rows, item => item.lines !== undefined && item.host !== undefined && item.visible) !== null, "the note of the wallpaper is gone");
        }

        function test_the_volume_stays_and_turns_off_without_sound() {
            const volume = find(head, item => item.pill !== undefined && item.off !== undefined);
            verify(volume !== null && volume.visible, "the volume is missing for a wallpaper without sound");
            compare([volume.off, volume.reason], [true, "This wallpaper has no sound"]);
            const at = volume.mapToItem(head, 0, 0).x;
            head.daemon.current = {
                "volume": 0.5,
                "outputs": {
                    "X-1": {
                        "kind": "video",
                        "sound": "on"
                    }
                }
            };
            compare([volume.visible, volume.off, volume.mapToItem(head, 0, 0).x], [true, false, at]);
        }

        when: windowShown
    }
}
