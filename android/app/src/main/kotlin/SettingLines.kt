package io.github.reiwand

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import org.json.JSONObject

enum class Block(val label: Int) { Privacy(R.string.block_privacy), Wallpapers(R.string.block_wallpapers), Screen(R.string.block_screen), Phone(R.string.block_phone), About(R.string.block_about) }

class Knobs(
    val main: Main,
    val values: Map<String, String>,
    val report: JSONObject,
    val changes: Int,
    val set: (String, String) -> Unit,
    val change: (() -> Any?) -> Unit,
) {
    fun on(key: String, value: String) = values[key] == value

    operator fun get(key: String) = values[key].orEmpty()
}

class Line(
    val label: Int,
    val block: Block,
    val more: Boolean = false,
    val always: Boolean = true,
    val inside: List<Int> = emptyList(),
    val draw: @Composable (Knobs) -> Unit,
)

@Composable
private fun flip(k: Knobs, label: Int, key: String, on: String, off: String, sub: String? = null) =
    Switch(stringResource(label), k.on(key, on), sub) { k.set(key, if (it) on else off) }

private val PRIVACY = listOf(
    Line(R.string.private_mode, Block.Privacy) { flip(it, R.string.private_mode, Net.PRIVATE, "on", "off", stringResource(R.string.private_mode_sub)) },
)

private val WALLPAPERS = listOf(
    Line(R.string.fit, Block.Wallpapers) { Pick(stringResource(R.string.fit), fitWords(), it["fit"]) { v -> it.set("fit", v) } },
    Line(R.string.fade, Block.Wallpapers) { k ->
        Switch(stringResource(R.string.fade), k["transition.kind"] != Passage.NONE, stringResource(passageNote(k.values))) {
            k.set("transition.kind", if (it) Passage.OWN else Passage.NONE)
        }
    },
    Line(R.string.hide_mature, Block.Wallpapers) { flip(it, R.string.hide_mature, "library.hide_mature", "true", "false") },
    Line(R.string.allow_flashing, Block.Wallpapers) {
        flip(it, R.string.allow_flashing, "playback.allow_flashing", "true", "false", stringResource(R.string.allow_flashing_sub))
    },
    Line(R.string.auto_update, Block.Wallpapers) { k ->
        val on = k.on(Updates.AUTO, "true")
        flip(k, R.string.auto_update, Updates.AUTO, "true", "false", stringResource(if (on) R.string.auto_update_on else R.string.auto_update_off))
    },
    Line(R.string.auto_refresh, Block.Wallpapers, more = true) {
        flip(it, R.string.auto_refresh, Updates.SETTING, "true", "false", stringResource(R.string.auto_refresh_sub))
    },
    Line(R.string.show_mature, Block.Wallpapers, more = true) { flip(it, R.string.show_mature, Unveil.KEY, "true", "false") },
    Line(R.string.vote_counts, Block.Wallpapers, more = true) { flip(it, R.string.vote_counts, "repos.vote_counts", "true", "false") },
)

private val SCREEN = listOf(
    Line(R.string.quality, Block.Screen) { k ->
        Pick(stringResource(R.string.quality), qualityWords(), k["playback.quality"], inSub = true, more = allLevels()) { k.set("playback.quality", it) }
        CostWarning(k.report)
    },
    Line(R.string.battery_fps, Block.Screen) { k ->
        Pick(stringResource(R.string.battery_fps), animationWords(), k["playback.max_fps"]) { k.set("playback.max_fps", it) }
    },
    Line(R.string.pause_below, Block.Screen) { k -> PausePick(stringResource(R.string.pause_below), k["pause.on_battery"]) { k.set("pause.on_battery", it) } },
    Line(R.string.video_sound, Block.Screen, inside = listOf(R.string.volume)) { k ->
        flip(k, R.string.video_sound, "playback.muted", "false", "true")
        Loudness(k.values[VOLUME], k.on("playback.muted", "false")) { k.set(VOLUME, it) }
    },
    Line(R.string.duck, Block.Screen) { flip(it, R.string.duck, "playback.duck", "true", "false") },
    Line(R.string.scene_capture, Block.Screen) { flip(it, R.string.scene_capture, "playback.scene_capture", "true", "false") },
    Line(R.string.convert_videos, Block.Screen) { k ->
        Pick(stringResource(R.string.convert_videos), convertWords(), k[Convert.SETTING]) { k.set(Convert.SETTING, it) }
    },
    Line(
        R.string.filter,
        Block.Screen,
        more = true,
        inside = listOf(R.string.home_screen, R.string.lock_screen, R.string.filter_follows_home, R.string.filter_look, R.string.show_as_it_is),
    ) { Grade(it.main) },
    Line(R.string.lowest_below, Block.Screen, more = true) { k ->
        Pick(stringResource(R.string.lowest_below), lowestWords(), k["playback.lowest_below_percent"]) { k.set("playback.lowest_below_percent", it) }
    },
    Line(R.string.system_colors, Block.Screen, more = true) { k ->
        Pick(stringResource(R.string.system_colors), colorWords(), k["system_colors"]) { k.set("system_colors", it) }
    },
    Line(R.string.charger_fps, Block.Screen, more = true) { k ->
        Pick(stringResource(R.string.charger_fps), chargerWords(), k["charger_fps"]) { k.set("charger_fps", it) }
    },
    Line(R.string.hdr_output, Block.Screen, more = true) { k ->
        Pick(stringResource(R.string.hdr_output), hdrWords(), k["playback.hdr"]) { k.set("playback.hdr", it) }
    },
    Line(R.string.backend, Block.Screen, more = true) { k -> Pick(stringResource(R.string.backend), backendWords(), k["backend"]) { k.set("backend", it) } },
)

val SETTING_LINES = PRIVACY + WALLPAPERS + SCREEN + PHONE + ABOUT
