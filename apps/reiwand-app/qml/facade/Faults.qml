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

    function fix(text) {
        const deeds = {
            [App.tr("The account is signed out.")]: [App.tr("Sign in"), () => applicationWindow().activate("account")],
            [App.tr("This needs an account.")]: [App.tr("Add an account"), () => applicationWindow().activate("account")],
            [App.tr("Wallpapers that flash are not allowed.")]: [App.tr("Allow"), () => App.act("SetOption", ["playback.allow_flashing", "true"])]
        };
        return deeds[String(text ?? "")] ?? null;
    }

    function told(name, message) {
        if (!message)
            return "";
        return App.backend.said(String(name ?? ""), String(message));
    }

    function source(name, error) {
        const text = String(error ?? "");
        if (text === "")
            return App.tr("It could not reach %1", name);
        told("", text);
        const code = /status (?:client|server) error \((\d+)/.exec(text);
        if (code)
            return App.tr("%1 answered with error %2", name, code[1]);
        if (/no connection|error sending request|connection refused|dns/i.test(text))
            return App.tr("There is no connection with %1. Try again later or check the network.", name);
        if (/timed out|timeout/i.test(text))
            return App.tr("%1 does not answer", name);
        if (/json|decod|pars|expected|invalid/i.test(text))
            return App.tr("%1 sent an answer Reiwand cannot read", name);
        return App.tr("%1 could not bring photos", name);
    }
}
