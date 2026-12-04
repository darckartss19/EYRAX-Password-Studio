package studio.eyrax.core

import kotlin.test.*

class EntryBrowserTest {
    private fun entry(id: ULong, title: String, category: String, group: String, subgroup: String) =
        MobileEntry(id, title, "usuario-$id", "https://sitio-$id.invalid", category, group, subgroup, false, 28u, true)

    private val entries = listOf(
        entry(1u, "Correo", "Personal", "Equipo", "General"),
        entry(2u, "Cuenta laboral", "Trabajo", "Equipo", "Administración"),
        entry(3u, "Otra cuenta", "Trabajo", "Equipo", "General"),
        entry(4u, "Servidor", "Trabajo", "Infra", "General")
    )

    @Test
    fun searchMatchesOnlyMetadataAndDoesNotModifyTheInput() {
        assertEquals(listOf(2uL, 3uL), EntryBrowser.filter(entries, " CUENTA ", emptyList()).map { it.id })
        assertEquals(listOf(2uL), EntryBrowser.filter(entries, "USUARIO-2", emptyList()).map { it.id })
        assertEquals(listOf(3uL), EntryBrowser.filter(entries, "sitio-3.invalid", emptyList()).map { it.id })
        assertEquals(listOf(2uL), EntryBrowser.filter(entries, "administración", emptyList()).map { it.id })
        assertTrue(EntryBrowser.filter(entries, "contraseña-ficticia-no-es-metadato", emptyList()).isEmpty())
        assertEquals(entries, EntryBrowser.filter(entries, "", emptyList()))
        assertEquals("Correo", entries[0].title)
    }

    @Test
    fun navigationScopesDuplicateNamesToTheirExactParentAndCombinesTheQuery() {
        assertEquals(listOf("Personal", "Trabajo"), EntryBrowser.children(entries, "", emptyList()))
        assertEquals(listOf("Trabajo"), EntryBrowser.children(entries, "cuenta", emptyList()))
        assertEquals(listOf("Equipo"), EntryBrowser.children(entries, "cuenta", listOf("Trabajo")))
        assertEquals(listOf("Equipo", "Infra"), EntryBrowser.children(entries, "", listOf("Trabajo")))
        assertEquals(listOf("Administración", "General"), EntryBrowser.children(entries, "", listOf("Trabajo", "Equipo")))
        assertEquals(listOf(2uL, 3uL), EntryBrowser.filter(entries, "", listOf("Trabajo", "Equipo")).map { it.id })
        assertEquals(listOf(3uL), EntryBrowser.filter(entries, "", listOf("Trabajo", "Equipo", "General")).map { it.id })
        assertTrue(EntryBrowser.filter(entries, "Correo", listOf("Trabajo", "Equipo")).isEmpty())
        assertTrue(EntryBrowser.children(entries, "", listOf("Trabajo", "Equipo", "General")).isEmpty())
        assertTrue(EntryBrowser.filter(entries, "", listOf("Tra")).isEmpty())
        assertFailsWith<IllegalArgumentException> { EntryBrowser.filter(entries, "", listOf("a", "b", "c", "d")) }
    }
}
