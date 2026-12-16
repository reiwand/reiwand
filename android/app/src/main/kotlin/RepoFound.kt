package io.github.reiwand

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp

@Composable
internal fun Found(cover: String, title: String, line: String, more: @Composable () -> Unit, trailing: @Composable () -> Unit) = Row(
    Modifier.fillMaxWidth().heightIn(min = Measure.row).padding(horizontal = Measure.margin, vertical = Measure.e2),
    Arrangement.spacedBy(Measure.e3),
    Alignment.CenterVertically,
) {
    Cover(cover)
    Column(Modifier.weight(1f)) {
        Text(title, style = Type.row)
        Text(line, color = tones.mist, style = Type.foot)
        more()
    }
    trailing()
}

@Composable
private fun Cover(spec: String) {
    val image by preview(spec)
    val frame = Modifier.size(COVER_WIDTH, COVER_HEIGHT).clip(RoundedCornerShape(Measure.rControl))
    image?.let { Image(it, null, frame, contentScale = ContentScale.Crop) } ?: Box(frame.background(tones.nightHigh))
}

private val COVER_WIDTH = 72.dp
private val COVER_HEIGHT = 40.dp
