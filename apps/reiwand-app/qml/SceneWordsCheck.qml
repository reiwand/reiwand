import QtQuick
import io.github.reiwand.app

QtObject {
    function exercise() {
        const each = SceneWords.label("prewarm_each", "/scene/particles/rockets/children/1/prewarm_each");
        if (each !== App.tr("Warm-up of each child"))
            throw new Error("fields: the warm-up of a follow child has no name of its own: " + each);
        const births = {
            "key": "births",
            "widget": "variant",
            "options": ["engine", "alpha"]
        };
        const named = births.options.map(option => SceneOptions.name(births, option));
        if (named.join() !== [App.tr("Drawn by Reiwand"), App.tr("Written in a table")].join())
            throw new Error("fields: the births of an emitter read as words of other fields: " + named.join());
    }
}
