package studio.eyrax.core

/** Browses metadata only; this type has no password, OTP seed or code. */
object EntryBrowser {
    private fun location(entry: MobileEntry) = listOf(entry.category, entry.group, entry.subgroup)

    fun filter(entries: List<MobileEntry>, query: String, path: List<String>): List<MobileEntry> {
        require(path.size <= 3)
        val text = query.trim()
        return entries.filter { entry ->
            location(entry).take(path.size) == path &&
                listOf(entry.title, entry.username, entry.url, entry.category, entry.group, entry.subgroup)
                    .any { it.contains(text, ignoreCase = true) }
        }
    }

    fun children(entries: List<MobileEntry>, query: String, path: List<String>): List<String> {
        require(path.size <= 3)
        if (path.size == 3) return emptyList()
        return filter(entries, query, path).map { location(it)[path.size] }.distinct().sorted()
    }
}
