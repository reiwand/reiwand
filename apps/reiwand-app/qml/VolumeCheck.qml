import QtQuick
import io.github.reiwand.app

// The shared volume slider: lit as one pill only with the focus, the arrows and the wheel move it by the
// same step, and on a page that scrolls the wheel is taken only with the focus.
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
            must(!knob.lit && !knob.pill.visible, "without the focus is lit");
            knob.slider.forceActiveFocus(Qt.MouseFocusReason);
            must(knob.lit && knob.pill.visible, "a click on it does not light it");
            check.frame.forceActiveFocus();
            must(!knob.pill.visible, "it stays lit after the focus left");
            knob.slider.forceActiveFocus(Qt.TabFocusReason);
            must(knob.lit && knob.pill.visible && knob.pill.radius === knob.pill.height / 2, "with the focus is not one lit pill");
            must(!knob.slider.handle.lit, "its knob draws a second focus ring inside the pill");
            App.backend.press(Qt.Key_Right, 0);
            const step = knob.value - 0.5;
            must(step > 0, "the arrows do not move a volume slider");
            const at = knob.slider.mapToItem(null, knob.slider.width / 2, knob.slider.height / 2);
            App.backend.wheel(at.x, at.y, 120);
            must(Math.abs(knob.value - (0.5 + 2 * step)) < 1e-6, "the wheel does not move a volume slider by the step of the arrows: " + knob.value);
            App.backend.wheel(at.x, at.y, -240);
            must(Math.abs(knob.value - 0.5) < 1e-6, "the wheel does not move a volume slider down: " + knob.value);
            const off = deep.slider.mapToItem(null, deep.slider.width / 2, deep.slider.height / 2);
            App.backend.wheel(off.x, off.y, 120);
            must(deep.value === 0.5, "without the focus takes the wheel from a page that scrolls");
            deep.slider.forceActiveFocus();
            App.backend.wheel(off.x, off.y, 120);
            must(deep.value > 0.5, "with the focus does not take the wheel on a page that scrolls");
        } finally {
            knob.destroy();
            page.destroy();
        }
    }
}
