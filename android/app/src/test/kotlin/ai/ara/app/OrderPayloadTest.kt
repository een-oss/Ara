package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Store spec B10: the Telegram order payload contract. */
class OrderPayloadTest {
    private val allowed = Regex("^[A-Za-z0-9_-]+$")

    @Test fun payloadShape() {
        val p = orderPayload("study-assistant", "device-abc-123")
        assertTrue(p.length <= 64)
        assertTrue(allowed.matches(p))
        assertTrue(p.startsWith("study-assistant_"))
    }

    @Test fun deterministicAndDeviceBound() {
        assertEquals(orderPayload("a", "dev1"), orderPayload("a", "dev1"))
        assertTrue(orderPayload("a", "dev1") != orderPayload("a", "dev2"))
    }

    @Test fun unsafeCharsCleaned() {
        val p = orderPayload("ad/don id.", "dev")
        assertTrue(allowed.matches(p))
    }
}
