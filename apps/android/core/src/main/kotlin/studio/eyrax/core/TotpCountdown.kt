package studio.eyrax.core

/** A stale code is hidden on expiry or a backward clock jump, then fetched again. */
object TotpCountdown {
    fun remaining(generatedAt: ULong, lifetime: ULong, nowSeconds: Long): Int {
        if (nowSeconds < 0 || lifetime !in 1uL..60uL || nowSeconds.toULong() < generatedAt) return 0
        val elapsed = nowSeconds.toULong() - generatedAt
        return if (elapsed >= lifetime) 0 else (lifetime - elapsed).toInt()
    }
}
