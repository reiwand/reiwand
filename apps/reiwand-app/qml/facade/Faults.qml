pragma Singleton
import QtQuick

QtObject {
    function kind(name) {
        return String(name ?? "").split(".").pop();
    }

    function said(error, own) {
        const name = String(error?.name ?? "");
        const told = App.backend.said(name, String(error?.message ?? error ?? ""));
        const mine = (own ?? {})[kind(name)];
        return mine !== undefined ? mine : told;
    }

    function told(name, message) {
        if (!message)
            return "";
        return App.backend.said(String(name ?? ""), String(message));
    }

    function source(name, error) {
        const text = String(error ?? "");
        const code = /status (?:client|server) error \((\d+)/.exec(text);
        if (code)
            return App.tr("%1 answered with error %2", name, code[1]);
        if (/no connection|error sending request|connection refused|timed out|dns/i.test(text)) {
            told("", text);
            return App.tr("There is no connection with %1. Try again later or check the network.", name);
        }
        return text === "" ? App.tr("It could not reach %1", name) : told("", text);
    }
}
