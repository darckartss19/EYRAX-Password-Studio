package studio.eyrax.core

enum class MasterPhraseError { TOO_SHORT, TOO_LONG }

/** Match the Rust vault's UTF-8 byte bounds without keeping another secret copy. */
fun masterPhraseError(utf8Bytes: Int): MasterPhraseError? = when {
    utf8Bytes < 16 -> MasterPhraseError.TOO_SHORT
    utf8Bytes > 1024 -> MasterPhraseError.TOO_LONG
    else -> null
}
