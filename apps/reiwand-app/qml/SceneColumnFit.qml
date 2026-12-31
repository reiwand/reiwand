import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

Connections {
    id: fit

    function words(item) {
        if (!(item.parent instanceof ColumnLayout) || item.Layout.fillWidth)
            return;
        const label = item.text !== undefined && item.wrapMode !== undefined && item.pressed === undefined;
        const check = item.checkable === true && item.text !== "" && item.contentItem?.wrapMode !== undefined;
        if (!label && !check)
            return;
        const text = label ? item : item.contentItem;
        text.wrapMode = Text.Wrap;
        text.elide = Text.ElideNone;
        item.Layout.fillWidth = true;
        if (check)
            item.Layout.maximumWidth = Qt.binding(() => item.implicitWidth);
    }

    function walk(item) {
        for (const kid of item.children ?? []) {
            words(kid);
            walk(kid);
        }
    }

    function onInfoChanged() {
        Qt.callLater(walk, target);
    }

    Component.onCompleted: walk(target)
}
