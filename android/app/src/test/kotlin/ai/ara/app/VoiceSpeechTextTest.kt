package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Test

/** Pure-logic coverage for the spoken-text cleanup (code-review item 7h):
 *  Markdown markers and URLs must not be read aloud by TTS. */
class VoiceSpeechTextTest {

    @Test
    fun urlsAreRemoved() {
        assertEquals("see docs", VoiceOutput.stripForSpeech("see https://example.com/a docs"))
    }

    @Test
    fun markdownBoldAndHeadersAreRemoved() {
        assertEquals("Important note", VoiceOutput.stripForSpeech("**Important** ## note"))
    }

    @Test
    fun markdownLinksKeepTheirText() {
        assertEquals("read the guide", VoiceOutput.stripForSpeech("read [the guide](https://x.example)"))
    }

    @Test
    fun whitespaceCollapses() {
        assertEquals("a b", VoiceOutput.stripForSpeech("a   \n\n b"))
    }

    @Test
    fun emptyInputStaysEmpty() {
        assertEquals("", VoiceOutput.stripForSpeech("   "))
    }
}
