package io.github.reiwand

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import kotlin.math.roundToInt
import org.json.JSONObject

@Composable
fun OwnSound(main: Main, item: Item, form: JSONObject) {
    var level by remember(item.uid, item.loudness) { mutableFloatStateOf(item.loudness / 100f) }
    val none = when {
        !item.video && !item.scene && !item.web -> R.string.volume_none_photo
        item.scene && !item.web && !item.reel && !form.optBoolean("sounds") -> R.string.volume_none_scene
        else -> null
    }
    if (none == null) {
        Toggle(stringResource(R.string.wallpaper_sound), !item.silent) {
            main.act { ask("sound", "uids" to listOf(item.uid), "muted" to (!it).toString()) }
        }
    }
    val all = remember(item.uid, item.silent) { Native.setting(MUTED, null) != "true" }
    val reason = stringResource(none ?: if (item.silent) R.string.volume_own_off else R.string.volume_all_off)
    Rail(
        stringResource(R.string.wallpaper_volume), "${(level * 100).roundToInt()} %", level, 0f..1f, 19, none == null && !item.silent && all,
        reason = reason,
        change = { level = it },
    ) { main.act { ask("sound", "uids" to listOf(item.uid), "volume" to (it * 100).roundToInt().toString()) } }
}

private const val MUTED = "playback.muted"
