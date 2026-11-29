package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Store spec A1: the catalog is untrusted remote input. */
class AddonParserTest {
    @Test fun validManifestParses() {
        val c = AddonParser.parse("""{"version":3,"min_app_version":4,"addons":[
            {"id":"a","name_ar":"أ","name_en":"A","status":"available","price_egp_eg":50},
            {"id":"b","name_en":"B","status":"coming_soon"}
        ]}""".trimIndent())
        assertEquals(3, c.schemaVersion)
        assertEquals(4, c.minAppVersion)
        assertEquals(2, c.addons.size)
        assertEquals(0, c.skipped)
        assertTrue(c.addons[0].available)
        assertEquals(3.0, c.addons[0].minRamGb, 0.001) // explicit default
    }

    @Test fun invalidEntriesSkippedNotFatal() {
        val c = AddonParser.parse("""{"version":1,"addons":[
            {"name_en":"no id"},
            {"id":"ok","name_en":"Fine"},
            {"id":42},
            "not even an object"
        ]}""".trimIndent())
        assertEquals(listOf("ok"), c.addons.map { it.id })
        assertEquals(3, c.skipped)
    }

    @Test fun emptyCatalogIsEmptyNotCrash() {
        val c = AddonParser.parse("""{"version":1,"addons":[]}""")
        assertTrue(c.addons.isEmpty())
        assertEquals(0, c.skipped)
    }

    @Test fun wrongTypesFallBackToDefaults() {
        val c = AddonParser.parse("""{"version":"oops","addons":[{"id":"x","name_en":"X","order":"many","min_ram_gb":"lots"}]}""")
        assertEquals(1, c.schemaVersion) // optInt fallback
        assertEquals(99, c.addons[0].order)
        assertEquals(3.0, c.addons[0].minRamGb, 0.001)
    }

    @Test fun freeAddonsAndMonthlyBilling() {
        val c = AddonParser.parse("""{"version":3,"addons":[
            {"id":"arabic-proofreader","name_en":"P"},
            {"id":"x","name_en":"X","free":true},
            {"id":"study-assistant","name_en":"S"},
            {"id":"y","name_en":"Y","duration_days":30}
        ]}""")
        assertTrue(c.addons[0].free)          // free by id even without the flag
        assertTrue(c.addons[1].free)
        assertEquals(null, c.addons[0].billingDays)
        assertEquals(30, c.addons[2].billingDays) // paid default: monthly
        assertTrue(c.addons[3].isMonthly)
    }

    @Test fun renewalDiscountParsesAndClamps() {
        val c = AddonParser.parse("""{"version":3,"addons":[
            {"id":"a","name_en":"A","renewal_discount_percent":20},
            {"id":"b","name_en":"B"},
            {"id":"c","name_en":"C","renewal_discount_percent":500}
        ]}""")
        assertEquals(20, c.addons[0].renewalDiscountPercent)
        assertEquals(0, c.addons[1].renewalDiscountPercent)
        assertEquals(100, c.addons[2].renewalDiscountPercent)
    }
}
