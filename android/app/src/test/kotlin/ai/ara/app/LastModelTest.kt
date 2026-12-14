package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class LastModelTest {
    @Test
    fun nothingToDoWhenTheCoreAlreadyHasAModel() {
        assertEquals(emptyList<String>(), LastModel.candidates("qwen-1.5b", "granite-2b", listOf("granite-2b")))
    }

    @Test
    fun theModelLoadedLastIsReloadedAfterARestart() {
        assertEquals(
            listOf("granite-2b"),
            LastModel.candidates(null, "granite-2b", listOf("granite-2b")),
        )
    }

    @Test
    fun aRememberedModelThatIsNoLongerInstalledIsNotTried() {
        // Deleted from the Models screen: the stale preference must not win.
        assertEquals(emptyList<String>(), LastModel.candidates(null, "granite-2b", listOf("qwen-1.5b", "smollm-3b")))
    }

    @Test
    fun theRememberedModelIsStillTriedWhenTheInstallListIsUnknown() {
        assertEquals(listOf("granite-2b"), LastModel.candidates(null, "granite-2b", emptyList()))
    }

    @Test
    fun aDownloadThatWasNeverLoadedIsPickedUpWhenItIsTheOnlyOne() {
        // The owner's case: the model downloaded but the app was killed before
        // it ever loaded, so no preference was stored.
        assertEquals(listOf("granite-2b"), LastModel.candidates(null, null, listOf("granite-2b")))
    }

    @Test
    fun severalInstalledModelsWithNoMemoryStayUntouched() {
        assertEquals(emptyList<String>(), LastModel.candidates(null, null, listOf("a", "b")))
    }

    @Test
    fun aStaleMemoryFallsBackToTheOnlyInstalledModel() {
        assertEquals(listOf("qwen-1.5b"), LastModel.candidates(null, "gone", listOf("qwen-1.5b")))
    }

    @Test
    fun aCloudIdIsNeverRememberedOrReloaded() {
        assertEquals(emptyList<String>(), LastModel.candidates(null, "cloud:ara-online/proxy", listOf("a", "b")))
        assertNull(LastModel.toRemember("cloud:ara-online/proxy"))
        assertEquals("granite-2b", LastModel.toRemember("granite-2b"))
        assertNull(LastModel.toRemember(null))
    }
}
