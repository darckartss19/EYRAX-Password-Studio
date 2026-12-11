package studio.eyrax.core

import java.nio.file.Files
import java.nio.file.Path
import kotlin.test.*

class NativeVaultTest {
    @Test
    fun realUriReviewRequiresApprovalAndPersistsWithoutReturningTheSeed() = withVault { vault, _ ->
        val master = "synthetic-kotlin-uri-master".encodeToByteArray()
        val uri = "otpauth://totp/Example%3Aalice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example".encodeToByteArray()
        try {
            vault.create("uri.eyrax", master)
            val id = vault.addLogin("Synthetic URI", "alice", "https://example.invalid", "synthetic-password".encodeToByteArray())
            val before = vault.summary().revision
            val review = vault.reviewTotpUri(id, uri)
            assertEquals("alice", review.account); assertEquals("Example", review.issuer)
            assertEquals("SHA-1", review.algorithm); assertEquals(6u, review.digits); assertEquals(30u, review.period)
            assertFalse(review.toString().contains("GEZDGNBV"))
            assertEquals(before, vault.summary().revision)
            assertFailsWith<MobileException> { vault.configureTotpUri(id, uri, false) }
            assertFailsWith<MobileException> { vault.reviewTotpUri(id, byteArrayOf(-1)) }
            assertEquals(before, vault.summary().revision)
            vault.configureTotpUri(id, uri, true)
            assertContentEquals("287082".encodeToByteArray(), vault.totpAt(id, 59u).value)
            vault.save("uri-configured.eyrax"); vault.lock(false); vault.open("uri-configured.eyrax", master)
            assertContentEquals("287082".encodeToByteArray(), vault.totpAt(id, 59u).value)
            vault.lock(false)
            assertFailsWith<MobileException> { vault.reviewTotpUri(id, uri) }
        } finally { master.fill(0); uri.fill(0) }
    }

    @Test
    fun realTotpRequiresConfirmationPersistsAndStaysPrivate() = withVault { vault, _ ->
        val master = "fictitious-kotlin-totp-master".encodeToByteArray()
        val seed = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".encodeToByteArray()
        try {
            vault.create("totp.eyrax", master)
            val id = vault.addLogin("TOTP", "demo", "https://example.invalid", "fictitious-password".encodeToByteArray())
            assertFailsWith<MobileException> { vault.configureTotp(id, seed, "SHA1", 8u, 30u, false) }
            vault.configureTotp(id, seed, "SHA1", 8u, 30u, true)
            vault.save("configured-totp.eyrax")
            val revision = vault.summary().revision
            val code = vault.totpAt(id, 59u)
            assertContentEquals("94287082".encodeToByteArray(), code.value)
            assertEquals(59uL, code.generatedAt)
            assertEquals(1uL, code.secondsRemaining)
            code.value.fill(0)
            assertEquals(revision, vault.summary().revision)
            assertFalse(vault.summary().dirty)
            assertTrue(vault.summary().entries.single().totp)
            vault.proposeReplacement(id, "fictitious-pending-password".encodeToByteArray())
            assertFailsWith<MobileException> { vault.removeTotp(id, true) }
            vault.finish(false)
            vault.suspend()
            assertFailsWith<MobileException> { vault.totpAt(id, 59u) }
            vault.resume(master)
            vault.lock(false)
            vault.open("configured-totp.eyrax", master)
            assertContentEquals("94287082".encodeToByteArray(), vault.totpAt(id, 59u).value)
            assertFailsWith<MobileException> { vault.removeTotp(id, false) }
            vault.removeTotp(id, true)
            assertFalse(vault.summary().entries.single().totp)
            assertFailsWith<MobileException> { vault.totpAt(id, 59u) }
        } finally { master.fill(0); seed.fill(0) }
    }

    @Test
    fun realAuditReturnsOnlyCurrentActiveFindingsAndPreservesTheVault() = withVault { vault, folder ->
        val master = "fictitious-kotlin-audit-master".encodeToByteArray()
        try {
            assertFailsWith<MobileException> { vault.audit() }
            vault.create("audit.eyrax", master)
            val first = vault.addLogin("Primera", "demo", "https://example.invalid", "ficticia-123".encodeToByteArray())
            val second = vault.addLogin("Segunda", "otro", "https://other.invalid", "ficticia-123".encodeToByteArray())
            vault.save("saved-audit.eyrax")
            val bytes = Files.readAllBytes(folder.resolve("saved-audit.eyrax"))
            val revision = vault.summary().revision
            val findings = vault.audit()
            assertEquals(setOf(first, second), findings.map { it.id }.toSet())
            assertTrue(findings.all { it.short && it.reused })
            assertFalse(findings.toString().contains("ficticia-123"))
            assertEquals(revision, vault.summary().revision)
            assertFalse(vault.summary().dirty)
            val proposed = vault.proposeReplacement(first, "fictitious-unique-new-password".encodeToByteArray())
            assertEquals(2, vault.audit().size)
            assertContentEquals(proposed, vault.pendingProposalPassword())
            vault.finish(true)
            assertEquals(second, vault.audit().single().id)
            assertTrue(vault.audit().single().short)
            assertFalse(vault.audit().single().reused)
            vault.trashEntry(second, true)
            assertTrue(vault.audit().isEmpty())
            vault.suspend()
            assertFailsWith<MobileException> { vault.audit() }
            vault.resume(master)
            assertTrue(vault.audit().isEmpty())
            assertContentEquals(bytes, Files.readAllBytes(folder.resolve("saved-audit.eyrax")))
            vault.lock(true)
            assertFailsWith<MobileException> { vault.audit() }
        } finally { master.fill(0) }
    }

    @Test
    fun realManualReplacementAndHistoryRequireApproval() = withVault { vault, _ ->
        val master = "fictitious-kotlin-history-master".encodeToByteArray()
        val replacement = "ficticia-manual-ñ-🙂".encodeToByteArray()
        try {
            vault.create("history.eyrax", master)
            val id = vault.addLogin("Historial", "demo", "https://example.invalid", "fictitious-original".encodeToByteArray())
            val revision = vault.summary().revision
            assertTrue(vault.passwordHistory(id).isEmpty())
            assertContentEquals(replacement, vault.proposeReplacement(id, replacement))
            assertContentEquals("fictitious-original".encodeToByteArray(), vault.reveal(id))
            assertEquals(revision, vault.summary().revision)
            assertFailsWith<MobileException> { vault.addLogin("Otra", "", "", "fictitious-other".encodeToByteArray()) }
            assertFailsWith<MobileException> { vault.save("pending-must-not-save.eyrax") }
            assertFailsWith<MobileException> { vault.lock(false) }
            assertFailsWith<MobileException> { vault.proposeReplacement(id, "other-fictitious".encodeToByteArray()) }
            vault.suspend()
            assertFailsWith<MobileException> { vault.passwordHistory(id) }
            vault.resume(master)
            assertContentEquals(replacement, vault.pendingProposalPassword())
            vault.finish(true)
            val historical = vault.passwordHistory(id).single()
            assertContentEquals("fictitious-original".encodeToByteArray(), vault.proposeHistory(id, historical))
            vault.finish(false)
            assertContentEquals(replacement, vault.reveal(id))
            vault.proposeHistory(id, historical)
            vault.finish(true)
            vault.save("restored-history.eyrax")
            vault.lock(false)
            vault.open("restored-history.eyrax", master)
            assertEquals(2, vault.passwordHistory(id).size)
            assertContentEquals("fictitious-original".encodeToByteArray(), vault.reveal(id))
        } finally { master.fill(0); replacement.fill(0) }
    }

    @Test
    fun realTrashSurvivesBackupAndRestoresBeforeExplicitPurge() = withVault { vault, _ ->
        val master = "fictitious-kotlin-trash-master".encodeToByteArray()
        val recovery = "independent-kotlin-trash-recovery".encodeToByteArray()
        try {
            vault.create("initial.eyrax", master)
            val id = vault.addLogin("Cuenta retirada", "demo", "https://example.invalid", "fictitious-trash-password".encodeToByteArray())
            assertFailsWith<MobileException> { vault.trashEntry(id, false) }
            vault.trashEntry(id, true)
            assertTrue(vault.summary().entries.isEmpty())
            assertEquals("demo", vault.summary().trash.single().username)
            val backup = vault.exportBackup(recovery)
            vault.lock(true)
            vault.restoreBackup(backup, "recovered.eyrax", recovery, master)
            assertEquals(id, vault.summary().trash.single().id)
            vault.restoreEntry(id)
            assertContentEquals("fictitious-trash-password".encodeToByteArray(), vault.reveal(id))
            vault.trashEntry(id, true)
            assertFailsWith<MobileException> { vault.purgeEntry(id, false) }
            vault.purgeEntry(id, true)
            assertTrue(vault.summary().trash.isEmpty())
            assertFailsWith<MobileException> { vault.restoreEntry(id) }
        } finally { master.fill(0); recovery.fill(0) }
    }

    @Test
    fun realBackupRestoresWithAnIndependentPhraseAndANewMaster() = withVault { vault, folder ->
        val master = "fictitious-kotlin-master".encodeToByteArray()
        val recovery = "independent-fictitious-kotlin-recovery".encodeToByteArray()
        val newMaster = "new-fictitious-kotlin-master".encodeToByteArray()
        try {
            vault.create("original.eyrax", master)
            val id = vault.addLogin("Respaldo", "demo", "https://example.invalid", "fictitious-backup-secret".encodeToByteArray())
            vault.editLogin(id, "Cuenta organizada", "usuario", "https://editada.invalid")
            vault.moveEntry(id, "Trabajo", "Equipo", "Administración")
            val encrypted = vault.exportBackup(recovery)
            assertContentEquals("EYRAX01".encodeToByteArray(), encrypted.copyOfRange(0, 7))
            vault.lock(true)
            assertFailsWith<MobileException> { vault.restoreBackup(encrypted, "restored.eyrax", master, newMaster) }
            assertFalse(Files.exists(folder.resolve("restored.eyrax")))
            vault.restoreBackup(encrypted, "restored.eyrax", recovery, newMaster)
            assertEquals("Cuenta organizada", vault.summary().entries.single().title)
            assertEquals("Trabajo", vault.summary().entries.single().category)
            assertEquals("Equipo", vault.summary().entries.single().group)
            assertEquals("Administración", vault.summary().entries.single().subgroup)
            assertContentEquals("fictitious-backup-secret".encodeToByteArray(), vault.reveal(id))
            vault.lock(false)
            assertFailsWith<MobileException> { vault.open("restored.eyrax", recovery) }
            vault.open("restored.eyrax", newMaster)
            assertContentEquals("fictitious-backup-secret".encodeToByteArray(), vault.reveal(id))
        } finally { master.fill(0); recovery.fill(0); newMaster.fill(0) }
    }

    private fun withVault(block: (MobileVault, Path) -> Unit) {
        val work = Path.of(System.getProperty("eyrax.test.work")).toAbsolutePath().normalize()
        Files.createDirectories(work)
        val folder = Files.createTempDirectory(work, "kotlin-vault-").toRealPath()
        try {
            MobileVault(folder.toString()).use { block(it, folder) }
        } finally {
            check(folder.startsWith(work.toRealPath()))
            check(folder.toFile().deleteRecursively())
        }
    }

    @Test
    fun realLibraryPreservesEncryptionAndManualApproval() = withVault { vault, folder ->
        val master = "synthetic-kotlin-master".encodeToByteArray()
        val password = "ficticia-ñ-🙂".encodeToByteArray()
        try {
            assertFalse(vault.isOpen())
            assertFalse(vault.isProtected())
            vault.create("initial.eyrax", master)
            assertTrue(vault.isOpen())
            val id = vault.addLogin("Cuenta sintética", "user", "https://example.invalid", password)
            val before = vault.summary()
            assertFalse(before.toString().contains("ficticia-ñ"))
            assertContentEquals(password, vault.reveal(id))
            val first = vault.propose(id, listOf("Bosque", "Luna", "Rio"), 28u, true)
            assertEquals(28, first.size)
            assertContentEquals(password, vault.reveal(id))
            vault.finish(false)
            assertEquals(before.revision, vault.summary().revision)
            val accepted = vault.propose(id, listOf("Bosque", "Luna", "Rio"), 28u, true)
            vault.finish(true)
            vault.save("confirmed.eyrax")
            assertFailsWith<MobileException> { vault.save("confirmed.eyrax") }
            val bytes = Files.readAllBytes(folder.resolve("confirmed.eyrax"))
            assertContentEquals("EYRAX01".encodeToByteArray(), bytes.copyOfRange(0, 7))
            assertFalse(bytes.toString(Charsets.ISO_8859_1).contains(accepted.toString(Charsets.UTF_8)))
            vault.lock(false)
            assertFailsWith<MobileException> { vault.reveal(id) }
            assertFailsWith<MobileException> { vault.open("confirmed.eyrax", "incorrect-master".encodeToByteArray()) }
            vault.open("confirmed.eyrax", master)
            assertContentEquals(accepted, vault.reveal(id))
            first.fill(0)
            accepted.fill(0)
        } finally {
            master.fill(0)
            password.fill(0)
        }
    }

    @Test
    fun realLibraryRejectsPathsAndProtectsUnsavedState() = withVault { vault, _ ->
        val master = "synthetic-kotlin-master".encodeToByteArray()
        try {
            for (name in listOf("../outside.eyrax", "/outside.eyrax", "sub/file.eyrax", "sub\\file.eyrax", ".hidden.eyrax")) {
                assertFailsWith<MobileException> { vault.create(name, master) }
            }
            vault.create("local.eyrax", master)
            val id = vault.addLogin("Background", "user", "https://example.invalid", "fictitious-password".encodeToByteArray())
            assertFailsWith<MobileException> { vault.propose(id, listOf("one"), 28u, true) }
            assertFailsWith<MobileException> { vault.lock(false) }
            val proposed = vault.propose(id, listOf("Bosque", "Luna", "Rio"), 20u, false)
            vault.suspend()
            assertTrue(vault.isProtected())
            assertFalse(vault.isOpen())
            assertFailsWith<MobileException> { vault.summary() }
            assertFailsWith<MobileException> { vault.reveal(id) }
            assertFailsWith<MobileException> { vault.pendingProposalPassword() }
            assertFailsWith<MobileException> { vault.resume("incorrect-master".encodeToByteArray()) }
            vault.resume(master)
            assertFalse(vault.isProtected())
            assertTrue(vault.summary().dirty)
            assertContentEquals("fictitious-password".encodeToByteArray(), vault.reveal(id))
            assertEquals(id, vault.pendingProposal()!!.entryId)
            assertContentEquals(proposed, vault.pendingProposalPassword())
            vault.finish(true)
            assertContentEquals(proposed, vault.reveal(id))
            assertNull(vault.pendingProposal())
            proposed.fill(0)
            vault.lock(true)
        } finally { master.fill(0) }
    }
}
