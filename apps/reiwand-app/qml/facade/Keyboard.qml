pragma Singleton

import QtQuick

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
}
