pragma Singleton
import QtQuick

QtObject {
    readonly property var looks: ["none", "warm", "cool", "golden", "vivid", "punch", "muted", "matte", "fade", "mono", "noir", "sepia", "dusk", "mint", "rose", "night"]

    function names(tr) {
        return [tr("None"), tr("Warm"), tr("Cool"), tr("Golden"), tr("Vivid"), tr("Punch"), tr("Subdued"), tr("Matte"), tr("Faded"), tr("Black and white"), tr("Noir"), tr("Sepia"), tr("Dusk"), tr("Mint"), tr("Rose"), tr("Night")];
    }

    function said(tr, filter) {
        if (!filter)
            return tr("None");
        const at = looks.indexOf(filter.look ?? "none");
        return at > 0 ? names(tr)[at] : tr("Adjusted");
    }
}
