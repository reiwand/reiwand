package io.github.reiwand

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject

fun Main.convert(uid: String, name: String, asked: Boolean, keep: Boolean = Convert.chosen() == Convert.KEEP): String? {
    if (!asked && Convert.chosen() == Convert.OFF) return null
    val path = (runCatching { answer(Native::library, "item", arrayOf("uid" to uid)) }.getOrNull() as? JSONObject)?.optString("path").orEmpty()
    val size = path.takeIf { it.isNotEmpty() }?.let(Convert::plan) ?: return null
    if (!asked && Convert.saving(this)) return Convert.SAVER
    Converting.offer(this, Conversion(uid, path, File(name).nameWithoutExtension.ifEmpty { name }, keep, size, asked))
    return Convert.STARTED
}

@Composable
fun Conversions(only: String? = null) {
    Converting.progress.toList().filter { only == null || it.first == only }.forEach { (uid, done) ->
        Row(Modifier.fillMaxWidth().padding(Measure.margin, Measure.e1), Arrangement.spacedBy(Measure.e2), Alignment.CenterVertically) {
            Text(stringResource(R.string.converting, Converting.names[uid].orEmpty(), (done * 100).toInt()), Modifier.weight(1f))
            WordAction({ Converting.stop(uid) }) { Text(stringResource(R.string.convert_stop)) }
        }
        LinearProgressIndicator({ done }, Modifier.fillMaxWidth().padding(Measure.margin, 0.dp))
    }
}

@Composable
fun ConvertVideo(main: Main, item: Item) {
    val converting = item.uid in Converting.progress
    val plan by loaded<Pair<Int, Int>?>(null, item.path, converting) { Convert.plan(item.path) }
    if (converting) return Conversions(item.uid)
    plan ?: return
    val start = { keep: Boolean -> main.act { withContext(Dispatchers.IO) { main.convert(item.uid, item.title, asked = true, keep = keep) } }.let { } }
    Note(stringResource(R.string.convert_note))
    Row(Modifier.fillMaxWidth().padding(horizontal = Measure.margin, vertical = Measure.e1), Arrangement.spacedBy(Measure.e2)) {
        QuietAction({ start(false) }, Modifier.weight(1f)) { Text(stringResource(R.string.convert_now)) }
        QuietAction({ start(true) }, Modifier.weight(1f)) { Text(stringResource(R.string.convert_keep)) }
    }
}
