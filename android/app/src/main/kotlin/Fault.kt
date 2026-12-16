package io.github.reiwand

import androidx.compose.material3.Text
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource

@Composable
fun Fault(main: Main) {
    val told = main.fault.value ?: return
    val close = { main.fault.value = null }
    Sheet(close) {
        Text(told, Modifier.padding(horizontal = Measure.margin, vertical = Measure.e2).testTag("fault"), style = Type.text)
        QuietAction(close, Modifier.fillMaxWidth().padding(start = Measure.margin, end = Measure.margin, top = Measure.e4).testTag("fault_close")) {
            Text(stringResource(R.string.close))
        }
    }
}
