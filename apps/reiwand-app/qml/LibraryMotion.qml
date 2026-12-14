import QtQuick
import io.github.reiwand.app

ListRow {
    id: motion

    required property var pkg
    required property string uid
    readonly property bool kept: !!pkg && (pkg.confirmed ?? []).includes("motion")

    visible: !!pkg && pkg.kind === "scene" && pkg.photosensitive !== true
    kind: "switch"
    text: App.tr("Keep moving")
    note: App.tr("Even when the desktop asks for reduced motion")
    checked: kept
    onToggled: {
        App.act(checked ? "Confirm" : "Unconfirm", [[uid], "motion"], "Library1");
        checked = Qt.binding(() => motion.kept);
    }
}
