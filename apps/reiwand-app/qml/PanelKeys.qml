import QtQuick
import io.github.reiwand.app

QtObject {
    id: keys

    required property QtObject panel
    required property Item body
    required property Item main
    required property Item calm
    readonly property Item at: body.Window.activeFocusItem
    readonly property var hints: {
        const pressed = pressable(at) ? at.text : main.visible && !panel.destructive ? panel.primary : "";
        const press = pressed !== "" ? [{
                "keys": ["Intro"],
                "text": pressed
            }] : [];
        return [{
                "keys": ["Tab"],
                "text": App.tr("Next part")
            }].concat(press, [{
                "keys": ["Esc"],
                "text": App.tr("Close")
            }]);
    }

    function pressable(item) {
        return !!item && item.pressed !== undefined && item.checkable !== undefined && typeof item.text === "string";
    }

    function pressEnter() {
        if (at === calm) {
            panel.rejected();
            panel.close();
        } else if (at !== main && pressable(at)) {
            if (at.enabled)
                at.clicked();
        } else if (main.visible && panel.ready && (at === main || !panel.destructive)) {
            panel.accept();
        }
    }
}
