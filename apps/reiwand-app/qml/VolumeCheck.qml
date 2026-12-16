import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property Item frame

    function must(ok, text) {
        if (!ok)
            throw new Error("volume slider: " + text);
    }

    function exercise() {
        const make = (parent, props) => Qt.createComponent("VolumeSlider.qml").createObject(parent, Object.assign({
                    "z": 100,
                    "from": 0,
                    "to": 1,
                    "value": 0.5,
                    "speaker": "speaker-high",
                    "speakerText": "probe"
                }, props));
        const knob = make(frame, {
            "x": 500,
            "y": 150
        });
        const page = Qt.createQmlObject("import QtQuick; Flickable { z: 100; x: 500; y: 250; width: 400; height: 100; contentHeight: 400 }", frame);
        const deep = make(page.contentItem, {});
        try {
            const centre = item => item.mapToItem(null, item.width / 2, item.height / 2);
            const at = centre(knob.slider);
            App.backend.pointer(3, 5, 5);
            must(!knob.lit && !knob.pill.visible, "it is lit at rest");
            App.backend.pointer(3, at.x, at.y);
            must(knob.lit && knob.pill.visible, "the pointer over it does not light it");
            const speaker = centre(knob.button);
            App.backend.pointer(3, speaker.x, speaker.y);
            must(knob.pill.visible, "the pointer over its speaker does not light it");
            App.backend.pointer(3, 5, 5);
            must(!knob.pill.visible, "it stays lit after the pointer left");
            App.backend.wheel(at.x, at.y, 120);
            must(knob.value > 0.5, "the wheel needs a click first");
            knob.value = 0.5;
            knob.slider.forceActiveFocus(Qt.TabFocusReason);
            must(!knob.lit && !knob.pill.visible, "the keyboard focus lights the pill, which says that the pointer is over it");
            must(knob.slider.handle.lit, "the slider with the keyboard focus has no focus ring of the style");
            must(!ringed(knob.button), "the speaker shows a focus ring while the slider has the focus");
            knob.button.forceActiveFocus(Qt.TabFocusReason);
            must(ringed(knob.button) && !knob.slider.handle.lit && !knob.pill.visible, "the speaker with the keyboard focus does not show the ring alone");
            knob.slider.forceActiveFocus(Qt.TabFocusReason);
            App.backend.press(Qt.Key_Right, 0);
            const step = knob.value - 0.5;
            must(step > 0, "the arrows do not move a volume slider");
            App.backend.wheel(at.x, at.y, 120);
            must(Math.abs(knob.value - (0.5 + 2 * step)) < 1e-6, "the wheel does not move it by the step of the arrows: " + knob.value);
            App.backend.wheel(speaker.x, speaker.y, -240);
            must(Math.abs(knob.value - 0.5) < 1e-6, "the wheel over its speaker does not move it down: " + knob.value);
            knob.slider.focus = false;
            const off = centre(deep.slider);
            App.backend.wheel(off.x, off.y, 120);
            must(deep.value > 0.5 && page.contentY === 0, "on a page that scrolls the wheel over it does not move it alone: " + deep.value + " " + page.contentY);
            muted(knob);
            row();
        } finally {
            knob.destroy();
            page.destroy();
        }
    }

    function ringed(button) {
        const ring = CheckKit.find(button.background, item => item.corner !== undefined);
        return !!ring && ring.visible;
    }

    function muted(knob) {
        const rail = knob.slider.background.children[0];
        must(Qt.colorEqual(rail.color, Look.frost) && Qt.colorEqual(knob.slider.handle.color, Look.frost), "it is not drawn full of light at rest");
        knob.muted = true;
        must(Qt.colorEqual(rail.color, Look.mistLow), "a muted volume still fills its rail with light");
        must(Qt.colorEqual(knob.slider.handle.color, Look.mistLow), "a muted volume still has a lit knob");
        must(knob.slider.enabled, "a muted volume cannot be moved to unmute it");
        knob.muted = false;
        must(Qt.colorEqual(rail.color, Look.frost), "the rail stays dim after the volume is unmuted");
    }

    function row() {
        const field = value => ({
                "key": "volume",
                "kind": "slider",
                "label": "Volume",
                "min": 0,
                "max": 100,
                "step": 1,
                "value": value
            });
        const option = Qt.createComponent("SceneOption.qml").createObject(check.frame, {
            "modelData": field(20)
        });
        try {
            must(option.volume && option.at === 20, "a scene's volume row is not a volume slider");
            option.at = 80;
            option.moved(80);
            option.modelData = field(20);
            must(option.at === 80, "a scene's volume jumps back to its old value after it is let go: " + option.at);
            const other = Object.assign(field(5), {
                "key": "speed"
            });
            option.modelData = other;
            must(!option.volume, "another slider of the scene lights as a volume");
            const find = item => item.handle !== undefined && item.inverted !== undefined ? item : Array.from(item.children).map(find).find(f => f) ?? null;
            const slider = find(option);
            must(!!slider && !slider.inverted, "an options slider is drawn for a light ground at rest");
            option.forceActiveFocus(Qt.TabFocusReason);
            must(slider.inverted && Qt.colorEqual(slider.handle.color, Look.night), "the slider of a focused options row vanishes on its light ground");
            option.focus = false;
            must(!slider.inverted, "the slider stays dark after its row lost the focus");
        } finally {
            option.destroy();
        }
    }

    function told() {
        const now = Qt.createComponent("NowVolume.qml").createObject(frame, {
            "muted": true
        });
        const muted = now?.level.speakerText;
        if (now)
            now.muted = false;
        const loud = now?.level.speakerText;
        now?.destroy();
        must(muted === App.tr("Unmute everything") && loud === App.tr("Mute everything"), "the speaker of the header does not say what a click does: " + muted + " / " + loud);
        const bar = Qt.createComponent("NowPlayback.qml").createObject(frame, {
            "screen": "probe",
            "playlist": null,
            "info": {
                "kind": "image"
            }
        });
        const quiet = Array.from(bar.controls).find(child => child.level !== undefined);
        const where = quiet.x;
        bar.info = {
            "kind": "video",
            "sound": "on"
        };
        must(quiet.visible && !quiet.off && quiet.x === where, "the volume moves or hides when the wallpaper has sound");
        bar.info = {
            "kind": "image"
        };
        must(quiet.visible && quiet.off && quiet.reason === App.tr("This wallpaper has no sound"), "the volume is not kept, off, for a wallpaper without sound");
        bar.destroy();
    }
}
