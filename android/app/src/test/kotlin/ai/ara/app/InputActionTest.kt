package ai.ara.app

import org.junit.Assert.assertEquals
import org.junit.Test

/** Controls spec 1: the input-bar button's state machine. */
class InputActionTest {
    @Test
    fun blankIdleIsMic() = assertEquals(InputAction.Mic, inputAction("", generating = false))

    @Test
    fun whitespaceOnlyIsMic() = assertEquals(InputAction.Mic, inputAction("   ", generating = false))

    @Test
    fun textIsSend() = assertEquals(InputAction.Send, inputAction("hello", generating = false))

    @Test
    fun generatingIsStop() = assertEquals(InputAction.Stop, inputAction("hello", generating = true))

    @Test
    fun generatingWithBlankInputIsStillStop() =
        assertEquals(InputAction.Stop, inputAction("", generating = true))
}
