package io.github.reiwand

import android.content.ClipData
import android.content.ClipboardManager
import android.os.Build
import android.widget.Toast
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

const val PERF_SECONDS = 30

object Perf {
    @Volatile
    var on = false
        private set

    @Volatile
    private var since = 0L

    fun record(start: Boolean) {
        Native.perf(start)
        on = start
        since = if (start) System.currentTimeMillis() else 0L
    }

    fun seconds(): Int = if (on) ((System.currentTimeMillis() - since) / 1000).toInt() else 0

    fun report(): String = buildString {
        append(Native.performance())
        append("android      ").append(Build.VERSION.SDK_INT).append('\n')
        append(Native.diagnostics())
        append('\n')
    }
}

@Composable
fun PerfControls() {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var recording by remember { mutableStateOf(Perf.on) }
    val copied = stringResource(R.string.perf_copied)
    Toggle(stringResource(R.string.perf_record), recording) {
        Perf.record(it)
        recording = it
    }
    if (recording) {
        var seconds by remember { mutableIntStateOf(Perf.seconds()) }
        LaunchedEffect(Unit) {
            while (seconds < PERF_SECONDS) {
                delay(1000)
                seconds = Perf.seconds()
            }
        }
        val words = if (seconds < PERF_SECONDS) stringResource(R.string.perf_watching, seconds, PERF_SECONDS) else stringResource(R.string.perf_ready)
        Progress(words, (seconds.toFloat() / PERF_SECONDS).coerceAtMost(1f))
    }
    WordAction({
        scope.launch {
            val text = withContext(Dispatchers.IO) { Perf.report() }
            context.getSystemService(ClipboardManager::class.java)?.setPrimaryClip(ClipData.newPlainText("Reiwand", text))
            Toast.makeText(context, copied, Toast.LENGTH_SHORT).show()
        }
    }, Modifier.padding(Measure.e2, 0.dp), enabled = recording) { Text(stringResource(R.string.perf_copy)) }
    if (!recording) Why(stringResource(R.string.perf_copy_why))
}
