import QtQuick
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Item {
    id: turn

    required property var gizmo
    readonly property var model: gizmo.model
    readonly property real ratio: gizmo.ratio

    function put(field, value, held) {
        if (turn.gizmo.free(field))
            return turn.gizmo.stage.place(turn.model, field, value);
        if (held & Qt.ShiftModifier)
            turn.gizmo.stage.page.run("set", {
                    "pointer": turn.model.pointer + "/" + field,
                    "value": value.map(v => Math.round(v * 1000) / 1000)
                });
    }

    anchors.fill: parent
    visible: gizmo.chosen

    SceneKnob {
        id: spin

        at: [turn.model.at[0], turn.model.box[1] - 24 / turn.ratio]
        ratio: turn.ratio
        label: App.tr("Turn")
        tint: Look.amber
        tip: turn.gizmo.free("rotation") ? App.tr("Drag sideways to turn the model, up and down to tip it") : App.tr("Linked: drag with Shift to unlink it and set a value")
        opacity: turn.gizmo.free("rotation") ? 1 : 0.4
        onMoved: (to, done) => {
            if (!done)
                return;
            const r = turn.gizmo.three("rotation");
            r[1] += (to[0] - turn.model.at[0]) * 0.5;
            r[0] += (to[1] - (turn.model.box[1] - 24 / turn.ratio)) * 0.5;
            turn.put("rotation", r, spin.held);
        }
    }

    SceneKnob {
        id: grow

        at: [turn.model.box[2], turn.model.box[3]]
        ratio: turn.ratio
        square: true
        label: App.tr("Size")
        tint: Look.amber
        tip: turn.gizmo.free("scale") ? App.tr("Drag away from the model to make it bigger") : App.tr("Linked: drag with Shift to unlink it and set a value")
        opacity: turn.gizmo.free("scale") ? 1 : 0.4
        onMoved: (to, done) => {
            if (!done)
                return;
            const at = turn.model.at, corner = [turn.model.box[2], turn.model.box[3]];
            const k = Math.max(0.01, Math.hypot(to[0] - at[0], to[1] - at[1]) / Math.max(Math.hypot(corner[0] - at[0], corner[1] - at[1]), 1e-3));
            turn.put("scale", turn.gizmo.three("scale").map(v => v * k), grow.held);
        }
    }
}
