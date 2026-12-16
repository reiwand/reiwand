package io.github.reiwand

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Text
import androidx.compose.material3.TimePicker
import androidx.compose.material3.TimePickerDefaults
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ClockSheet(close: () -> Unit, pick: (Int, Int) -> Unit) {
    val state = rememberTimePickerState(FIRST_HOUR, 0, is24Hour = true)
    val t = tones
    Sheet(close, stringResource(R.string.add_hour)) {
        TimePicker(
            state,
            Modifier.align(Alignment.CenterHorizontally).padding(horizontal = Measure.margin),
            colors = TimePickerDefaults.colors(
                clockDialColor = t.night,
                clockDialSelectedContentColor = t.night,
                clockDialUnselectedContentColor = t.frost,
                selectorColor = t.moon,
                containerColor = t.nightHigh,
                timeSelectorSelectedContainerColor = t.moon,
                timeSelectorUnselectedContainerColor = t.night,
                timeSelectorSelectedContentColor = t.night,
                timeSelectorUnselectedContentColor = t.frost,
            ),
        )
        Row(Modifier.fillMaxWidth().padding(start = Measure.margin, end = Measure.margin, top = Measure.e4), Arrangement.spacedBy(Measure.e2)) {
            QuietAction(close, Modifier.weight(1f)) { Text(stringResource(R.string.cancel)) }
            Action({ pick(state.hour, state.minute) }, Modifier.weight(1f)) { Text(stringResource(R.string.choose)) }
        }
    }
}

private const val FIRST_HOUR = 8
