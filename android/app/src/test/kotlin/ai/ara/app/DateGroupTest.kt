package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Test

/** Controls spec 5: history date grouping (pure, injected "today"). */
class DateGroupTest {
    private val day = 86_400_000L
    private val today = 1_800_000_000_000L // arbitrary midnight

    @Test fun sameDayIsToday() = assertEquals(0, dateGroup(today + 1000, today))
    @Test fun exactlyMidnightIsToday() = assertEquals(0, dateGroup(today, today))
    @Test fun oneMsBeforeMidnightIsYesterday() = assertEquals(1, dateGroup(today - 1, today))
    @Test fun threeDaysAgoIsThisWeek() = assertEquals(2, dateGroup(today - 3 * day, today))
    @Test fun sixDaysAgoIsThisWeek() = assertEquals(2, dateGroup(today - 6 * day, today))
    @Test fun eightDaysAgoIsOlder() = assertEquals(3, dateGroup(today - 8 * day, today))
    @Test fun missingTimestampIsOlder() = assertEquals(3, dateGroup(0, today))
}
