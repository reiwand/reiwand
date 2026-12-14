import QtQuick
import QtTest
import "plasmoid/contents/ui"
import "app" as App

Item {
    width: 400
    height: 320

    ScreenRow {
        id: row

        property var decided: []
        property var asked: []
        property var acts: []

        function i18n(text, ...values) {
            return values.reduce((done, value, at) => done.replace("%" + (at + 1), value), text);
        }

        width: 400
        name: "X-1"
        info: ({
                "item": "A",
                "playlist": null,
                "still_reason": "battery"
            })
        daemon: QtObject {
            property var current: ({})
            property var state: ({})

            function screen(name) {
                return name === "X-1" ? "Monitor" : name;
            }

            signal updated(string topic, var ids)

            function query(member, args, iface, onReply) {
                row.asked.push(member);
                if (member === "Thumbnail")
                    return onReply([Qt.resolvedUrl("green.png").toString()]);
                onReply({
                    "item": {
                        "title": "Storm",
                        "package": {
                            "content": "mature",
                            "photosensitive": true,
                            "confirmed": row.decided
                        }
                    }
                });
            }

            function act(member, args, iface) {
                row.acts.push([iface, member].concat(args));
            }

            function url(path) {
                return path;
            }
        }
    }

    Rows {
        id: rows

        y: 320
        width: 400
        names: ["X-1"]
        daemon: QtObject {
            property var current: ({
                    "outputs": {
                        "X-1": {
                            "item": ""
                        }
                    }
                })
            property var inputs: ({
                    "shown": {
                        "X-1": {
                            "scene": "s",
                            "granted": ["pointer"]
                        }
                    }
                })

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
    }

    App.Thumbnail {
        id: shown

        property var acts: []

        y: 220
        width: 120
        height: 80
        item: "B"
        source: Qt.resolvedUrl("green.png")
        mature: acts.length === 0
        scene: false
        daemon: QtObject {
            function tr(text) {
                return text;
            }

            function act(member, args, iface) {
                shown.acts = shown.acts.concat([[iface, member].concat(args)]);
            }
        }
    }

    TestCase {
        function find(item, test) {
            return test(item) ? item : Array.from(item.data ?? []).map(child => find(child, test)).find(found => found) ?? null;
        }

        function test_each_screen_has_its_row_and_its_permissions() {
            const screen = find(rows, item => item.name === "X-1" && item.single !== undefined);
            const permits = find(rows, item => item.listed !== undefined && item.granted !== undefined);
            verify(screen !== null, "a screen lost its row");
            compare([permits.visible, permits.listed], [true, ["pointer"]]);
        }

        function test_row_shows_the_wallpaper_and_its_actions() {
            tryVerify(() => row.thumb !== "");
            compare(row.asked, ["GetItem", "Thumbnail"]);
            tryCompare(row, "title", "Storm");
            const next = find(row, item => item.glyph === "skip-forward");
            const heart = find(row, item => item.glyph === "heart");
            const where = find(row, item => String(item.text ?? "") === "Monitor");
            compare([next.visible, next.off, where !== null], [true, true, true]);
            mouseClick(next);
            compare(row.acts, []);
            compare(find(row, item => String(item.text ?? "") === "Choose…"), null);
            compare(find(row, item => item.glyph === "dots-three"), null);
            compare(find(row, item => String(item.text ?? "").startsWith("Mature content")), null);
            row.info = {
                "item": "A",
                "playlist": {
                    "name": "Calm",
                    "position": 0,
                    "count": 3
                }
            };
            compare(next.off, false);
            verify(find(row, item => String(item.text ?? "").replace(/\u00a0/g, " ") === "Monitor\nList “Calm” · 1 of 3") !== null, "the list and its place are not written in full");
            mouseClick(next);
            compare(row.acts, [["Playlists1", "Next", "X-1"]]);
            mouseClick(heart);
            compare(row.acts[1], ["Library1", "SetFavorite", ["A"], true]);
        }

        function test_the_app_reveals_with_a_key() {
            const image = find(shown, item => item instanceof Image);
            const reveal = find(shown, item => String(item.text ?? "").startsWith("Mature content"));
            tryCompare(image, "status", Image.Ready);
            compare([image.implicitHeight, reveal.visible, reveal.activeFocusOnTab], [12, true, true]);
            reveal.forceActiveFocus();
            keyClick(Qt.Key_Space);
            compare(shown.acts, [["Library1", "Confirm", ["B"], "mature"]]);
            tryCompare(image, "implicitHeight", 32);
            mouseClick(image);
            compare([reveal.visible, shown.acts.length], [false, 1]);
        }

        when: windowShown
    }
}
