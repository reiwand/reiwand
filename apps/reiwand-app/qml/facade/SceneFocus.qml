pragma Singleton
import QtQuick

QtObject {
    property Item group: null

    signal canvasWanted

    function lit(item) {
        if (!group)
            return true;
        for (let at = item; at; at = at.parent) {
            if (at.focusTab !== undefined && at.rail !== undefined)
                return at === group;
        }
        return true;
    }
}
