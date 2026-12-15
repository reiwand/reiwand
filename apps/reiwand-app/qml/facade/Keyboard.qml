pragma Singleton

import QtQuick
import QtQuick.Controls as QQC2

QtObject {
    property bool used

    function skipped(item) {
        for (let at = item; at; at = at.parent) {
            if (at.skipsArrows === true)
                return true;
        }
        return false;
    }

    function arrow(from, forward) {
        let next = from.nextItemInFocusChain(forward);
        for (let tries = 0; next && next !== from && skipped(next) && tries < 1000; tries++)
            next = next.nextItemInFocusChain(forward);
        if (next && next !== from && !skipped(next))
            next.forceActiveFocus(Qt.TabFocusReason);
    }

    function restore(back) {
        if (!back || typeof back.forceActiveFocus !== "function")
            return;
        for (let item = back.Window.activeFocusItem; item; item = item.parent)
            if (item === QQC2.Overlay.overlay)
                return;
        back.focus = false;
        back.forceActiveFocus(Qt.TabFocusReason);
    }
}
