import QtQml
import io.github.reiwand.app

QtObject {
    required property var daemon

    function text(line) {
        const kinds = [["the effect ", " was left out: ", (id, why) => daemon.tr("The effect %1 was left out: %2", SceneWords.effect(id), why)], ["the effect ", " was drawn with its lighter variant: ", (id, why) => daemon.tr("The effect %1 was drawn with its lighter variant: %2", SceneWords.effect(id), why)], ["the layer ", " was left out: ", (id, why) => daemon.tr("The layer %1 was left out: %2", id, why)]];
        const kind = kinds.find(k => line.startsWith(k[0]) && line.includes(k[1]));
        if (!kind)
            return line;
        const at = line.indexOf(kind[1]);
        const why = line.slice(at + kind[1].length);
        const reasons = [["it is too slow for this graphics card", daemon.tr("it is too slow for this graphics card")], ["it stopped the graphics card or the program twice", daemon.tr("it stopped the graphics card or the program twice")], ["the graphics card or the program stopped twice", daemon.tr("the graphics card or the program stopped twice while it built or drew this effect")], ["the graphics card or the program stopped", daemon.tr("the graphics card or the program stopped while it drew this effect")], ["it kept the graphics card busy", daemon.tr("it kept the graphics card busy for too long")], ["its shader could not be checked", daemon.tr("its shader could not be checked")], ["the effects of the scene would do more than", daemon.tr("the effects of the scene would do more work than this graphics card allows")], ["the scene has more than", daemon.tr("the scene has more than 16 effects that keep a state")], ["its state textures would take", daemon.tr("its state textures would take too much memory")], ["its textures would take more than", daemon.tr("its textures would take too much memory")], ["its pictures do not fit in the picture memory", daemon.tr("its pictures do not fit in the picture memory of this device together with the others shown")], ["its picture could not be read", daemon.tr("its picture could not be read")], ["this device lights at most 8 lights", daemon.tr("this device lights at most 8 lights; the lights past the 8th are not drawn")], ["this device has no blendable half-float target", daemon.tr("this device has no blendable half-float target, so the particles do not refract")]];
        const found = reasons.find(r => why.startsWith(r[0]));
        if (!found || found[1].startsWith(found[0]))
            return line;
        return kind[2](line.slice(kind[0].length, at), found[1]);
    }

    function staying(lines) {
        return (lines ?? []).filter(l => l.startsWith("the effect ") && l.includes(" was left out: ")).length;
    }

    function level(info, state) {
        const reasons = {
            "battery": daemon.tr("lowered on battery"),
            "saver": daemon.tr("lowered while saving power"),
            "heat": daemon.tr("lowered while the computer is hot"),
            "slow": daemon.tr("lowered because its frames took too long on the graphics card"),
            "user": daemon.tr("chosen by you")
        };
        // Both scales are told from 1 to 4, so the weakest card is not “0”.
        const quality = daemon.tr("Scene quality: level %1 of 4", Number(info.quality.slice(1)) + 1);
        const tier = String(state?.tier ?? "").slice(1);
        const rank = Number(tier) + 1;
        const card = !tier ? "" : state.tier_measured ? daemon.tr("graphics card: class %1 of 4, measured on this computer", rank) : daemon.tr("graphics card: class %1 of 4, estimated from its model", rank);
        return [[reasons[info.quality_reason] ? quality + ": " + reasons[info.quality_reason] : quality, card].filter(t => t).join(" · "), timing(info)].filter(t => t).join("\n");
    }

    function timing(info) {
        const steps = {
            "measuring": daemon.tr("Frames are being measured."),
            "fits": daemon.tr("Frames fit: the level holds."),
            "lower": daemon.tr("Frames take longer than the target: the next time the scene is out of sight it goes down a level."),
            "room": daemon.tr("Frames have time to spare: the next time the scene is out of sight it tries the level above."),
            "lowest": daemon.tr("Frames take longer than the target at the lowest level: the scene keeps playing, with fewer frames a second.")
        };
        const step = steps[info.quality_verdict ?? ""];
        if (!step)
            return "";
        if (info.quality_frame_ms === null || info.quality_frame_ms === undefined)
            return daemon.tr("GPU time not measured yet. %1", step);
        return daemon.tr("Measured GPU time: %1 ms a frame, for a target of %2 ms. %3", Number(info.quality_frame_ms).toFixed(1), Number(info.quality_period_ms).toFixed(1), step);
    }

    function note(info) {
        const over = info.quality_budget > 0 && info.quality_cost > info.quality_budget;
        const auto = info.quality_auto ?? "";
        const left = staying(info.left_out);
        const kept = left ? daemon.tr("Effects left out to protect the graphics card stay out at every level: %1", left) : "";
        const cost = daemon.tr("This scene costs %1 units a frame at this level, more than the %2 this device is estimated to hold: frames may drop and battery use rise.", Number(info.quality_cost).toFixed(1), Number(info.quality_budget).toFixed(0));
        const period = Number(info.quality_period_ms);
        const slow = daemon.tr("Its frames take %1 ms on the graphics card, more than the %2 ms a frame has at %3 frames a second: frames drop and battery use rises.", Number(info.quality_frame_ms).toFixed(1), period.toFixed(1), period > 0 ? Math.round(1000 / period) : 0);
        const timed = info.quality_frame_ms !== null && info.quality_frame_ms !== undefined;
        if (auto === "lower")
            return [timed ? slow : cost, daemon.tr("Automatic quality would lower it."), kept].filter(t => t).join(" ");
        if (auto === "heavy" && over)
            return [cost, daemon.tr("It stays heavy at the lowest level, so frames may drop at every level."), kept].filter(t => t).join(" ");
        if (auto === "heavy")
            return [daemon.tr("This scene draws more model triangles than this device holds: frames may drop and battery use rise at every level."), kept].filter(t => t).join(" ");
        return "";
    }
}
