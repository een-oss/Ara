package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Pure-logic coverage for voice-pack state (code-review item 8):
 *  the verified marker (8e) and the retry backoff curve (8d). */
class VoicePackStateTest {

    @Test
    fun validMarkerMatchesSizeAndFlag() {
        val content = VoicePacks.markerContent(downloadedSize = 100, expectedSize = 100, downloadedAt = 42)
        assertTrue(VoicePacks.markerIsValid(content, 100))
    }

    @Test
    fun markerRejectsSizeMismatch() {
        val content = VoicePacks.markerContent(downloadedSize = 100, expectedSize = 100, downloadedAt = 42)
        assertFalse(VoicePacks.markerIsValid(content, 99))
    }

    @Test
    fun shortDownloadIsNotVerified() {
        val content = VoicePacks.markerContent(downloadedSize = 50, expectedSize = 100, downloadedAt = 42)
        assertFalse(VoicePacks.markerIsValid(content, 100))
    }

    @Test
    fun garbageMarkerIsRejected() {
        assertFalse(VoicePacks.markerIsValid("not json", 100))
    }

    @Test
    fun backoffDoublesFromFifteenSeconds() {
        assertEquals(15L, VoicePacks.backoffSeconds(1))
        assertEquals(30L, VoicePacks.backoffSeconds(2))
        assertEquals(60L, VoicePacks.backoffSeconds(3))
        assertEquals(120L, VoicePacks.backoffSeconds(4))
    }

    @Test
    fun backoffCapsAtFiveMinutes() {
        assertEquals(300L, VoicePacks.backoffSeconds(6))
        assertEquals(300L, VoicePacks.backoffSeconds(20))
    }
}
