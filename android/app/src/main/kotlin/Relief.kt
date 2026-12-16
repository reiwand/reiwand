package io.github.reiwand

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.OpenDocument
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject

private val STILL = mapOf("saver" to R.string.still_saver, "battery" to R.string.still_battery, "heat" to R.string.still_heat)
private val UNMOVED = mapOf(
    "no_map" to R.string.still_no_map,
    "building" to R.string.still_building,
    "failed" to R.string.still_failed,
    "flat" to R.string.still_flat,
)

@Composable
fun Relief(main: Main, uid: String, state: JSONObject) {
    val context = LocalContext.current
    val busy = Depth.working.value
    var consent by remember { mutableStateOf<JSONObject?>(null) }
    val off = stringResource(R.string.downloads_off)
    val open = rememberLauncherForActivityResult(OpenDocument()) { uri ->
        val file = uri?.let { runCatching { context.contentResolver.openFileDescriptor(it, "r") }.getOrNull() }
        file?.let { Depth.import(uid, it) }
    }
    val make: () -> Unit = {
        main.act {
            val model = withContext(Dispatchers.IO) { depth("model") as JSONObject }
            when {
                model.getBoolean("installed") -> Depth.make(uid)
                model.getBoolean("allowed") -> consent = model
                else -> main.toast(off)
            }
        }
    }
    val tune = { change: Pair<String, Any> -> main.act { withContext(Dispatchers.IO) { depth("parallax", "uid" to uid, change) } } }
    val moving = state.optBoolean("parallax")
    val build = state.optBoolean("map") && !state.optBoolean("layers") && busy == null
    Toggle(stringResource(R.string.parallax), moving) { on ->
        main.act {
            withContext(Dispatchers.IO) { depth("parallax", "uid" to uid, "on" to on) }
            if (on && build) Depth.layers(uid)
        }
    }
    if (moving && state.optString("still") == "no_model") {
        Note(stringResource(R.string.still_no_model, state.optString("model_size")), tones.coral)
        WordAction(make, Modifier.padding(horizontal = Measure.e2), enabled = busy == null) { Text(stringResource(R.string.get_depth_model)) }
    }
    val still = stringResource(R.string.parallax_off_reason)
    Level(stringResource(R.string.strength), state.optDouble("strength", 0.02).toFloat(), MIN_STRENGTH..MAX_STRENGTH, moving, still) { tune("strength" to it) }
    Level(stringResource(R.string.focus), state.optDouble("focus", 0.3).toFloat(), 0f..1f, moving) { tune("focus" to it) }
    run {
        val own = state.optJSONObject("fill")
        val chosen = own?.optString("chosen") ?: "simple"
        val rebuild = { change: Pair<String, Any> ->
            main.act {
                withContext(Dispatchers.IO) { depth("parallax", "uid" to uid, change) }
                if (state.optBoolean("map") && busy == null) Depth.layers(uid)
            }
        }
        val fills = listOf("simple" to stringResource(R.string.fill_simple), "lama" to stringResource(R.string.fill_lama))
        Choices(stringResource(R.string.parallax_fill), fills, chosen, enabled = moving) { rebuild("fill" to it) }
        WhatIs(stringResource(R.string.fill_note))
        if (moving) LamaNote(main, chosen == "lama", 0)
        Choices(stringResource(R.string.depth_layers), listOf(4, 5, 6).map { "$it" to "$it" }, "${own?.optInt("count", 5) ?: 5}", enabled = moving) { rebuild("layers" to it.toInt()) }
        if (moving) STILL[state.optString("paused")]?.let { Note(stringResource(it), tones.coral) }
    }
    val map = when {
        busy == uid -> R.string.depth_making
        state.optBoolean("map") -> if (moving) R.string.depth_ready else R.string.depth_kept
        else -> if (moving) R.string.depth_none else R.string.depth_missing
    }
    val layered = if (moving && state.optBoolean("map") && busy != uid) stringResource(if (state.optBoolean("layers")) R.string.layers_ready else R.string.layers_none) else null
    Note(listOfNotNull(stringResource(map), layered?.replaceFirstChar(Char::lowercase)).joinToString(" · "))
    if (moving && state.optBoolean("map")) {
        UNMOVED[state.optString("still")]?.let { Note(stringResource(it), tones.coral) }
        if (state.optJSONObject("fill")?.optString("used")?.isNotEmpty() == true) {
            WordAction({ Depth.layers(uid) }, Modifier.padding(horizontal = Measure.e2), enabled = busy == null) {
                Text(stringResource(R.string.make_layers))
            }
        }
    }
    Choices(
        stringResource(R.string.depth_device),
        listOf("auto" to stringResource(R.string.depth_device_auto), "cpu" to stringResource(R.string.depth_device_cpu)),
        Depth.device.value,
    ) { Depth.device.value = it }
    Row(Modifier.padding(horizontal = Measure.e2), Arrangement.spacedBy(Measure.e2), Alignment.CenterVertically) {
        val again = if (state.optBoolean("map")) R.string.remake_map else R.string.make_map
        WordAction(make, enabled = busy == null) { Text(stringResource(again)) }
        WordAction({ open.launch(arrayOf(PNG)) }, enabled = busy == null) { Text(stringResource(R.string.import_map)) }
    }
    if (state.optBoolean("map") && busy == null) Levels(main, uid, state)
    if (busy == uid) Row(Modifier.padding(horizontal = Measure.margin), Arrangement.spacedBy(Measure.e2), Alignment.CenterVertically) {
        val share = Depth.progress.floatValue
        val bar = Modifier.weight(1f)
        if (share < 0f) LinearProgressIndicator(bar) else LinearProgressIndicator({ share }, bar)
        WordAction(Depth::cancel) { Text(stringResource(R.string.cancel)) }
    }
    Depth.failure.value?.takeIf { it.first == uid && busy == null }?.let { (_, error) -> Note(LocalContext.current.told(error).ifBlank { error.javaClass.simpleName }, tones.coral) }
    consent?.let { model ->
        val terms = listOf("title", "size", "hosts", "license", "license_url").map(model::getString)
        val close = { consent = null }
        Question(stringResource(R.string.download_model), stringResource(R.string.model_terms, *terms.toTypedArray()), stringResource(R.string.download), stringResource(R.string.cancel), false, close) {
            close()
            Depth.make(uid)
        }
    }
}

@Composable
fun Level(label: String, saved: Float, range: ClosedFloatingPointRange<Float>, enabled: Boolean = true, reason: String? = null, save: (Float) -> Unit) =
    Glide(label, saved, range, enabled = enabled, reason = reason, save = save)

private const val PNG = "image/png"
private const val MIN_STRENGTH = 0.002f
private const val MAX_STRENGTH = 0.03f
