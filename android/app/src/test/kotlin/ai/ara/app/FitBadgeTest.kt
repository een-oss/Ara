package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Test

/** Controls 6 / item 15: plain-language fit badge thresholds. */
class FitBadgeTest {
    @Test fun fastIsExcellent() = assertEquals(0, fitBadge(20.0))
    @Test fun boundaryIsExcellent() = assertEquals(0, fitBadge(15.0))
    @Test fun midIsGood() = assertEquals(1, fitBadge(10.0))
    @Test fun boundaryIsGood() = assertEquals(1, fitBadge(8.0))
    @Test fun slowIsSlow() = assertEquals(2, fitBadge(3.5))
}
