import QtQuick

QtObject {
    readonly property string log: "journalctl --user -e"

    function logged(reply, shown) {
        if (reply?.error)
            said(reply.error.name, reply.error.message);
        return shown;
    }

    function said(name, message) {
        console.info("reiwand-tray: " + (name || "error") + ": " + message);
        switch (String(name ?? "").split(".").pop()) {
        case "NotFound":
            return i18n("It is no longer there. Refresh the list and try again.");
        case "Offline":
            return i18n("There is no network connection. Connect and try again.");
        case "Stale":
        case "Conflict":
            return i18n("It changed in the meantime. Look at it again and repeat.");
        case "FlashingDisabled":
            return i18n("Wallpapers that flash are not allowed. Allow them in Settings to use this one.");
        case "NoAnswer":
        case "NoReply":
        case "ServiceUnknown":
        case "NameHasNoOwner":
        case "Timeout":
            return i18n("The wallpaper service does not answer. It starts again by itself within a minute.");
        }
        return i18n("That did not work. The details are in the system log (%1).", log);
    }
}
