import QtQuick
import io.github.reiwand.app

QtObject {
    id: check

    required property var keys

    function sweep() {
        const walk = keys.walk;
        const bar = walk.gather(keys.host.contentItem, []).find(item => item.undoWords !== undefined && item.saving !== undefined);
        if (!bar)
            throw new Error("the editor has no top bar to narrow");
        const kept = bar.width;
        const over = [];
        const stages = [];
        for (let width = 700; width < 2400 && !stages.includes(0); width++) {
            bar.width = width;
            walk.rows.settle(bar);
            if (!stages.includes(bar.stage))
                stages.push(bar.stage);
            if (bar.implicitWidth > width + 0.5 && bar.stage < 3)
                over.push(width + " by " + Math.round(bar.implicitWidth - width));
        }
        bar.width = kept;
        walk.rows.settle(bar);
        if (over.length > 0)
            throw new Error("the top bar of the editor" + (bar.dirty ? " with unsaved edits" : "") + " does not fit in " + over.length + " widths: " + over[0] + " … " + over[over.length - 1]);
        if (stages.join() !== "3,2,1,0")
            throw new Error("the top bar of the editor does not give up its words in turn: " + stages.join());
    }
}
