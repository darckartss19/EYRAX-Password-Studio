package studio.eyrax.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class MasterPhraseTest {
    @Test fun rejectsShortWithoutChangingTheLimit() {
        for (size in listOf(0, 1, 15)) assertEquals(MasterPhraseError.TOO_SHORT, masterPhraseError(size))
        assertNull(masterPhraseError(16))
    }
    @Test fun rejectsOversized() {
        assertNull(masterPhraseError(1024))
        assertEquals(MasterPhraseError.TOO_LONG, masterPhraseError(1025))
    }
    @Test fun usesUtf8BytesRatherThanCharacters() {
        assertNull(masterPhraseError("é".repeat(8).encodeToByteArray().size))
        assertNull(masterPhraseError("🔒".repeat(4).encodeToByteArray().size))
        assertEquals(MasterPhraseError.TOO_SHORT, masterPhraseError("é".repeat(7).encodeToByteArray().size))
    }
}
