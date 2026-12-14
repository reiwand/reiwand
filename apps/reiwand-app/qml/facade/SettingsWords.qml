pragma Singleton
import QtQuick
import io.github.reiwand.app

QtObject {
    readonly property var passages: ["own", "fade", "none"]
    readonly property var levels: ["auto", "q3", "q2", "q1", "q0"]
    readonly property var reasons: ({
            "cut": App.tr("Last change: at once, without a transition."),
            "own": App.tr("Last change: the wallpaper's own transition."),
            "chosen": App.tr("Last change: what you chose."),
            "reduced": App.tr("Last change: a plain fade, because of less motion."),
            "fallen": App.tr("Last change: a plain fade, because the wallpaper's transition could not play."),
            "plain": App.tr("Last change: a plain fade, neither wallpaper brings a transition.")
        })

    function passage(value) {
        return ({
                "general": App.tr("Like every screen"),
                "own": App.tr("Each wallpaper's own"),
                "fade": App.tr("Fade"),
                "none": App.trc("transition", "None")
            })[value] ?? value;
    }

    function level(value) {
        return ({
                "none": App.tr("Like every screen"),
                "auto": App.trc("scene quality", "Automatic"),
                "q3": App.trc("scene quality", "Highest"),
                "q2": App.tr("Always high"),
                "q1": App.tr("Always reduced"),
                "q0": App.tr("Save battery")
            })[value] ?? value;
    }

    function quality(several, output, info, options) {
        const general = String(options["playback.quality"]);
        const chosen = several ? String(info.quality_choice ?? "none") : general;
        const values = (several ? ["none"] : []).concat(levels);
        if (!values.includes(chosen))
            values.push(chosen);
        const fixed = chosen.length === 2 && chosen[0] === "q";
        const lower = fixed && info.quality_auto === "lower";
        return {
            "key": several ? "playback.quality." + output : "playback.quality",
            "values": values,
            "words": values.map(value => level(value)),
            "current": values.indexOf(chosen),
            "note": fixed ? App.tr("You set it: it stays on battery") + (lower ? App.tr(", even though the automatic one would lower it now") : "") : ""
        };
    }

    // A color by its name when it has a plain one, else its hex code.
    function color(hex) {
        const code = String(hex ?? "").toLowerCase();
        return ({
                "#000000": App.tr("Black"),
                "#ffffff": App.tr("White"),
                "#808080": App.tr("Gray"),
                "#ff0000": App.tr("Red"),
                "#00ff00": App.tr("Green"),
                "#0000ff": App.tr("Blue"),
                "#ffff00": App.tr("Yellow")
            })[code.length === 9 && code.startsWith("#ff") ? "#" + code.slice(3) : code] ?? code;
    }

    function seconds(ms) {
        return App.tr("%1 s", Number(ms / 1000).toLocaleString(Qt.locale(), "f", 1));
    }

    // What the search shows of a row: its name, its value, its explanation and whether it is off.
    function entry(row, place) {
        return {
            "text": row.text,
            "value": row.kind === "choice" ? row.options[row.current] ?? "" : row.number || row.value,
            "explain": row.explain,
            "off": row.off,
            "place": place ?? ""
        };
    }

    function transition(several, output, info, options) {
        const general = String(options["transition.kind"]);
        const state = info.transition ?? {};
        const chosen = several ? String(state.own ?? "general") : general;
        const values = (several ? ["general"] : []).concat(passages);
        return {
            "key": several ? "transition.kind." + output : "transition.kind",
            "values": values,
            "words": values.map(value => passage(value)),
            "current": Math.max(0, values.indexOf(chosen)),
            "why": reasons[state.why ?? ""] ?? ""
        };
    }
}
