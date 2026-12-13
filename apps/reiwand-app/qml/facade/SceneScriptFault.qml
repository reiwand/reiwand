pragma Singleton

import QtQuick

QtObject {
    function of(page) {
        return App.state.previews?.[page.editor.output]?.error ?? "";
    }

    function file(error) {
        return (error.match(/([\w\/.-]+\.(?:js|mjs|ts)):\d+/) ?? [])[1] ?? "";
    }

    function line(error) {
        return Number((error.match(/line (\d+)/) ?? error.match(/:(\d+)(?::\d+)?\b/) ?? [])[1] ?? 0);
    }

    function count(page) {
        return (page.view.problems ?? []).length + (of(page) !== "" ? 1 : 0);
    }

    function open(page, error) {
        const code = page.docks?.code;
        if (!code || file(error) === "")
            return;
        page.layout?.reveal("code");
        code.openScript(file(error));
        if (line(error) > 0)
            code.script.jump(line(error));
    }
}
