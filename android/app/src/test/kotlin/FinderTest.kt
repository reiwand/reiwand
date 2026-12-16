package io.github.reiwand

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class FinderTest {
    @Test
    fun theSearchIgnoresCaseAndAccents() {
        assertTrue(finds("cafe", "Order at the café"))
        assertTrue(finds("  ORDER ", "Order at the café"))
        assertTrue(finds("", "Quality"))
        assertFalse(finds("zzqx", "Quality"))
    }

    @Test
    fun settingsAlsoFindTheControlsInsideARow() {
        val sound = SETTING_LINES.first { it.label == R.string.video_sound }
        assertTrue(R.string.volume in sound.inside)
        val filter = SETTING_LINES.first { it.label == R.string.filter }
        assertTrue(R.string.filter_look in filter.inside && R.string.lock_screen in filter.inside)
    }
}
