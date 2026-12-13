import QtQuick
import io.github.reiwand.app

QtObject {
    function exercise() {
        const each = SceneWords.label("prewarm_each", "/scene/particles/rockets/children/1/prewarm_each");
        if (each !== App.tr("Warm-up of each child"))
            throw new Error("fields: the warm-up of a follow child has no name of its own: " + each);
    }
}
