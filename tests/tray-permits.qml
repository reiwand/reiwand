import QtQuick
import QtTest
import "plasmoid/contents/ui"

Item {
    width: 400
    height: 600

    Permits {
        id: permits

        width: 400
        output: "DP-1"
        daemon: QtObject {
            property var calls: []
            property var refuse: null

            function tr(text) {
                return text;
            }

            function act(member, args, iface, onDone, onError) {
                calls.push([member].concat(args.map(arg => JSON.stringify(arg))).join(" "));
                if (refuse)
                    onError(refuse);
            }
        }
    }

    TestCase {
        function shown(granted, without, more) {
            return Object.assign({
                "shown": {
                    "DP-1": {
                        "scene": "pond",
                        "key": "sha256:pond",
                        "granted": granted,
                        "without": without
                    },
                    "preview:card-1": {
                        "scene": "sea",
                        "key": "",
                        "granted": [],
                        "without": ["rgb"]
                    }
                },
                "asking": {},
                "quiet": {},
                "clicks": []
            }, more ?? {});
        }

        function toggles() {
            const found = [];
            const walk = item => {
                for (const child of item.children) {
                    if (child.checkable === true && child.visible)
                        found.push(child);
                    walk(child);
                }
            };
            walk(permits);
            return found;
        }

        function toggle(input) {
            waitForItemPolished(permits);
            return toggles().find(item => item.modelData === input);
        }

        function init() {
            permits.daemon.calls = [];
            permits.daemon.refuse = null;
            permits.inputs = ({});
            permits.problem = "";
        }

        function test_nothing_asked_shows_nothing() {
            permits.inputs = shown([], []);
            verify(!permits.visible);
            compare(permits.listed.length, 0);
        }

        function test_the_switches_follow_what_the_screen_was_given() {
            permits.inputs = shown(["pointer"], ["audio", "rgb"]);
            compare(permits.listed.join(), "audio,pointer,rgb");
            verify(permits.visible);
            verify(!toggle("audio").checked);
            verify(toggle("pointer").checked);
            compare(toggle("pointer").text, "Pointer");
            compare(toggle("rgb").text, "RGB lighting");
        }

        function test_turning_a_switch_on_and_off_decides_like_the_app() {
            permits.inputs = shown(["pointer"], ["audio"]);
            mouseClick(toggle("audio"));
            compare(permits.daemon.calls, ['Decide "pond" "sha256:pond" ["audio"] []']);
            verify(!toggle("audio").checked, "the switch moved before the service said so");
            permits.daemon.calls = [];
            mouseClick(toggle("pointer"));
            compare(permits.daemon.calls, ['Decide "pond" "sha256:pond" [] ["pointer"]']);
        }

        function test_a_second_confirmation_shows_only_with_its_input_and_the_network() {
            permits.inputs = shown(["audio"], ["network", "audio_network"]);
            compare(permits.listed.join(), "audio,network");
            permits.inputs = shown(["audio", "network"], ["audio_network"]);
            compare(permits.listed.join(), "audio,network,audio_network");
            verify(!toggle("audio_network").checked, "the second confirmation was on by itself");
            verify(toggle("audio_network").leftPadding > toggle("network").leftPadding, "it is not under the network");
            permits.inputs = shown(["network"], ["audio", "audio_network"]);
            compare(permits.listed.join(), "audio,network");
        }

        function test_allowing_clicks_turns_them_on_for_the_screen() {
            permits.inputs = shown([], ["clicks"]);
            mouseClick(toggle("clicks"));
            compare(permits.daemon.calls, ['Decide "pond" "sha256:pond" ["clicks"] []', 'SetClicks "DP-1" true']);
            permits.daemon.calls = [];
            permits.inputs = shown([], ["clicks"], {
                "clicks": ["DP-1"]
            });
            mouseClick(toggle("clicks"));
            compare(permits.daemon.calls, ['Decide "pond" "sha256:pond" ["clicks"] []']);
        }

        function test_a_permission_waiting_for_the_notification_cannot_be_switched() {
            permits.inputs = shown([], ["audio", "pointer"], {
                "asking": {
                    "pond": ["audio"]
                }
            });
            verify(!toggle("audio").enabled);
            verify(toggle("pointer").enabled);
            verify(permits.waiting);
            permits.inputs = shown([], ["audio"], {
                "quiet": {
                    "pond": ["audio"]
                }
            });
            verify(!toggle("audio").enabled);
            verify(!permits.waiting && permits.closed);
        }

        function test_a_refusal_is_said_and_the_switch_stays_as_the_service_has_it() {
            permits.inputs = shown([], ["rgb"]);
            permits.daemon.refuse = {
                "name": "org.freedesktop.DBus.Error.AccessDenied",
                "message": "only the app, the tray and reiwand-ctl give wallpapers the network or lights"
            };
            mouseClick(toggle("rgb"));
            compare(permits.problem, "Reiwand could not change this permission now; try again, or change it in Reiwand.");
            verify(!toggle("rgb").checked);
            permits.daemon.refuse = {
                "name": "io.github.reiwand.Error.Unconfirmed",
                "message": "asked"
            };
            permits.problem = "";
            permits.inputs = Object.assign(shown([], ["audio"]), {
                "asking": undefined
            });
            mouseClick(toggle("audio"));
            verify(!toggle("audio").enabled, "an unconfirmed permission could be switched again");
            compare(permits.problem, "");
        }

        name: "tray-permits"
        when: windowShown
    }
}
