package io.github.reiwand

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp

object Hex {
    fun parse(text: String, alpha: Boolean): List<Int>? {
        val digits = text.trim().removePrefix("#")
        if (digits.length != 6 && !(alpha && digits.length == 8)) return null
        val channels = digits.chunked(2).map { it.toIntOrNull(16) ?: return null }
        return if (channels.size == 3) channels + 255 else channels
    }

    fun format(rgba: List<Int>, alpha: Boolean): String {
        val shown = if (alpha) rgba else rgba.take(3)
        return "#" + shown.joinToString("") { "%02x".format(it.coerceIn(0, 255)) }
    }
}

private fun color(rgba: List<Int>) = Color(rgba[0], rgba[1], rgba[2], rgba[3])

@Composable
internal fun Tint(label: String, value: String, alpha: Boolean, modifier: Modifier, enabled: Boolean, keep: (String) -> Unit) {
    var open by remember { mutableStateOf(false) }
    val rgba = Hex.parse(value, alpha) ?: listOf(0, 0, 0, 255)
    Row(modifier.clickable(enabled) { open = true }, verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(Measure.e8).background(color(rgba), CircleShape).border(1.dp, tones.nightLine, CircleShape))
        Text(label, Modifier.padding(start = Measure.e3), style = Type.group)
    }
    if (open) Mixer(label, rgba, alpha, { open = false }) {
        open = false
        keep(it)
    }
}

@Composable
private fun Mixer(label: String, start: List<Int>, alpha: Boolean, close: () -> Unit, keep: (String) -> Unit) {
    var rgba by remember { mutableStateOf(start) }
    var typed by remember { mutableStateOf(Hex.format(start, alpha)) }
    val channels = listOf(R.string.red, R.string.green, R.string.blue, R.string.opacity).take(if (alpha) 4 else 3)
    Sheet(close, label) {
        Box(Modifier.fillMaxWidth().padding(horizontal = Measure.margin).height(Measure.touch).background(color(rgba), RoundedCornerShape(Measure.rControl)))
        channels.forEachIndexed { at, name ->
            Rail(stringResource(name, rgba[at]), "", rgba[at].toFloat(), 0f..CHANNEL, change = { level ->
                rgba = rgba.toMutableList().also { it[at] = level.toInt() }
                typed = Hex.format(rgba, alpha)
            }) {}
        }
        TextBox(stringResource(R.string.hex_color), typed, { text ->
            typed = text
            Hex.parse(text, alpha)?.let { rgba = it }
        }, problem = stringResource(if (alpha) R.string.hex_color_bad_alpha else R.string.hex_color_bad).takeIf { Hex.parse(typed, alpha) == null }, kind = KeyboardType.Ascii)
        Row(Modifier.fillMaxWidth().padding(start = Measure.margin, end = Measure.margin, top = Measure.e4), Arrangement.spacedBy(Measure.e2)) {
            QuietAction(close, Modifier.weight(1f)) { Text(stringResource(R.string.cancel)) }
            Action({ keep(Hex.format(rgba, alpha)) }, Modifier.weight(1f)) { Text(stringResource(R.string.choose_color)) }
        }
    }
}

private const val CHANNEL = 255f
