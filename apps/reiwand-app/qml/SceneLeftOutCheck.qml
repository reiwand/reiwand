import QtQuick
import io.github.reiwand.app

QtObject {
    required property var page

    function fail(what) {
        throw new Error("effects left out: " + what);
    }

    function exercise() {
        const strip = Qt.createComponent("SceneLeftOut.qml").createObject(page, {
            "page": page,
            "width": 600
        });
        if (!strip)
            fail("the strip under the canvas does not build");
        strip.lines = [];
        if (strip.visible)
            fail("the strip shows with nothing left out");
        strip.lines = ["the effect haze was left out: it is too slow for this graphics card"];
        const said = Qt.createComponent("LeftOut.qml").createObject(strip, {
            "daemon": App
        }).text(strip.lines[0]);
        if (!strip.visible || strip.text !== said || !/haze/i.test(said) || !said.includes(App.tr("it is too slow for this graphics card")))
            fail("the strip says \"" + strip.text + "\" instead of \"" + said + "\"");
        const words = Qt.createComponent("LeftOut.qml").createObject(strip, {
            "daemon": App
        });
        const full = "its pictures do not fit in the picture memory of this device together with the others shown";
        const cases = [["the layer sky was left out: " + full, App.tr("The layer %1 was left out: %2", "sky", App.tr(full))], ["the layer sky was left out: its picture could not be read", App.tr("The layer %1 was left out: %2", "sky", App.tr("its picture could not be read"))], ["the layer lamp was left out: this device lights at most 8 lights; the lights past the 8th are not drawn", App.tr("The layer %1 was left out: %2", "lamp", App.tr("this device lights at most 8 lights; the lights past the 8th are not drawn"))], ["the layer rain was left out: this device has no blendable half-float target, so the particles do not refract", App.tr("The layer %1 was left out: %2", "rain", App.tr("this device has no blendable half-float target, so the particles do not refract"))], ["the effect haze was drawn with its lighter variant: its textures would take more than 64 MiB", App.tr("The effect %1 was drawn with its lighter variant: %2", SceneWords.effect("haze"), App.tr("its textures would take too much memory"))]];
        const plain = App.tr(full) === full;
        for (const pair of cases) {
            if (words.text(pair[0]) !== (plain && pair[0].startsWith("the layer ") ? pair[0] : pair[1]))
                fail("\"" + pair[0] + "\" reads \"" + words.text(pair[0]) + "\" instead of \"" + pair[1] + "\"");
        }
        if (words.text("the layer sky was left out: something new") !== "the layer sky was left out: something new")
            fail("a reason without words does not show as the service wrote it");
        if (words.staying(cases.map(pair => pair[0]).concat(["the effect haze was left out: it is too slow for this graphics card"])) !== 1)
            fail("layers and lighter variants are counted as effects that stay out at every level");
        strip.destroy();
    }
}
