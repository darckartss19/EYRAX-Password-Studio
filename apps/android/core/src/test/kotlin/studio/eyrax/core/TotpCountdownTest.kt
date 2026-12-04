package studio.eyrax.core

import kotlin.test.*

class TotpCountdownTest {
    @Test
    fun expiresAtTheBoundaryAndRejectsBackwardClockJumps() {
        assertEquals(1, TotpCountdown.remaining(59u, 1u, 59))
        assertEquals(0, TotpCountdown.remaining(59u, 1u, 60))
        assertEquals(0, TotpCountdown.remaining(59u, 1u, 58))
        assertEquals(30, TotpCountdown.remaining(60u, 30u, 60))
        assertEquals(1, TotpCountdown.remaining(60u, 30u, 89))
        assertEquals(0, TotpCountdown.remaining(60u, 30u, 90))
        assertEquals(0, TotpCountdown.remaining(60u, 30u, 120))
    }

    @Test
    fun invalidMetadataAndTimesNeverExtendAValidityWindow() {
        assertEquals(0, TotpCountdown.remaining(59u, 0u, 59))
        assertEquals(0, TotpCountdown.remaining(59u, 61u, 59))
        assertEquals(0, TotpCountdown.remaining(59u, 30u, -1))
        assertEquals(0, TotpCountdown.remaining(ULong.MAX_VALUE, 30u, Long.MAX_VALUE))
        assertEquals(1, TotpCountdown.remaining(20000000000u, 1u, 20000000000))
    }
}
