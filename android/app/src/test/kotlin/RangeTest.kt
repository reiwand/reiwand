package io.github.reiwand

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36], qualifiers = "es", application = android.app.Application::class)
class RangeTest {
    @Test
    fun aNumberFieldShowsItsRangeInTheFieldNotInItsTitle() {
        val context = RuntimeEnvironment.getApplication()
        val keep = JSONObject("""{"key": "keep", "type": "int", "min": 5, "max": 200}""")
        assertEquals(5 to 200, fieldRange(keep))
        assertEquals("De 5 a 200", context.getString(R.string.option_range, 5, 200))
        listOf(R.string.option_keep, R.string.option_count, R.string.option_days, R.string.option_max_items, R.string.option_market).forEach {
            assertFalse(context.getString(it), Regex("\\d|ejemplo").containsMatchIn(context.getString(it)))
        }
    }

    @Test
    fun aFieldWithoutLimitsHasNoRange() = assertNull(fieldRange(JSONObject("""{"key": "query", "type": "text", "min": 0, "max": 0}""")))
}
