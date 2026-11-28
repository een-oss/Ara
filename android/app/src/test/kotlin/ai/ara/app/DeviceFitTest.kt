package ai.ara.app

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Store spec B15/A7: the device-fit rule - totalMem under-reporting is
 *  tolerated (0.9 factor), free storage is not. */
class DeviceFitTest {
    private fun addon(minRam: Double, minFree: Long) = Addon(
        id = "t", kind = "roles", nameAr = "أ", nameEn = "A",
        descAr = "", descEn = "", icon = "ic_addon_pro", order = 0,
        status = "available", durationDays = null,
        minRamGb = minRam, minFreeMb = minFree,
        priceEgpEg = 50, priceUsdLow = "2.99", priceUsdMid = "4.99",
        priceUsdHigh = "7.99",
    )

    @Test fun exactFitPasses() {
        assertTrue(fitsDevice(4.0, 2000, addon(4.0, 2000)))
    }

    @Test fun underReportedTotalMemStillPasses() {
        // a "4 GB" phone reports ~3.7 GiB
        assertTrue(fitsDevice(3.7, 2000, addon(4.0, 2000)))
    }

    @Test fun clearlyShortRamFails() {
        assertFalse(fitsDevice(2.5, 2000, addon(4.0, 2000)))
    }

    @Test fun shortStorageFails() {
        assertFalse(fitsDevice(8.0, 500, addon(4.0, 2000)))
    }
}
