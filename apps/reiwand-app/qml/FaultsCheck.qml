import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var host

    function fail(what) {
        throw new Error("raw errors: " + what);
    }

    function exercise() {
        const raw = "error sending request for url (https://api.example.com/v1): dns error";
        const hidden = Faults.said({
            "name": "org.freedesktop.DBus.Error.Failed",
            "message": raw
        });
        if (hidden.includes("dns") || !hidden.includes("journalctl"))
            fail("an error that is not handled shows its raw text or does not say where the log is: " + hidden);
        const known = Faults.said({
            "name": "io.github.reiwand.Error.Offline",
            "message": raw
        });
        if (known !== App.tr("There is no network connection. Connect and try again."))
            fail("a known error does not say what happened and what to do: " + known);
        const card = Qt.createComponent("SourceCard.qml").createObject(host.contentItem, {
            "provider": {
                "id": "probe",
                "source": "probe",
                "kind": "unsplash",
                "state": "error",
                "offline": false,
                "items": 0,
                "last_error": "no connection: " + raw
            }
        });
        try {
            if (!card)
                fail("the source card does not load");
            if (card.problem !== App.tr("There is no connection with %1. Try again later or check the network.", card.kind.name))
                fail("a source that cannot sync shows the raw error: " + card.problem);
        } finally {
            card?.destroy();
        }
    }
}
