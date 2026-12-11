package studio.eyrax.android

import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import android.app.AlertDialog
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.InputFilter
import android.text.InputType
import android.text.method.PasswordTransformationMethod
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.WindowManager
import android.view.inputmethod.EditorInfo
import android.widget.*
import studio.eyrax.core.MobileEntry
import studio.eyrax.core.MobileSummary
import studio.eyrax.core.MobileVault
import studio.eyrax.core.MobileException
import studio.eyrax.core.MobilePendingProposal
import studio.eyrax.core.EntryBrowser
import studio.eyrax.core.MobileTrashEntry
import studio.eyrax.core.MobileAuditFinding
import studio.eyrax.core.MobileTotpCode
import studio.eyrax.core.MobileTotpUriReview
import studio.eyrax.core.TotpCountdown
import studio.eyrax.core.MasterPhraseError
import studio.eyrax.core.masterPhraseError
import java.util.concurrent.atomic.AtomicLong

/** Local prototype. Secrets are never put in saved instance state or logs. */
class MainActivity : ComponentActivity() {
    private val app get() = application as VaultApplication
    private val generation = AtomicLong()
    private val handler = Handler(Looper.getMainLooper())
    private lateinit var content: LinearLayout
    private lateinit var status: TextView
    private val buttons = mutableListOf<Button>()
    private val secrets = mutableListOf<EditText>()
    private val dialogs = mutableListOf<AlertDialog>()
    private var selected: ULong? = null
    private var visible = false
    private var busy = false
    private var proposalContext: Pair<MobilePendingProposal, MobileEntry>? = null
    private var backupDestination: Uri? = null
    private var restoreSource: Uri? = null
    private var documentNotice: String? = null
    private val backupDocumentLauncher = registerForActivityResult(ActivityResultContracts.CreateDocument("application/octet-stream")) { uri -> selectedDocument(true, uri) }
    private val restoreDocumentLauncher = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri -> selectedDocument(false, uri) }
    private var searchQuery = ""
    private var browsePath = emptyList<String>()
    private var showingTrash = false
    private val groupBack = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() { navigateUp() }
    }

    private fun updateBackHandling(enabled: Boolean) {
        groupBack.isEnabled = enabled
    }

    private fun navigateUp(): Boolean {
        if (!groupBack.isEnabled) return false
        if (visible && !busy) {
            if (showingTrash) showingTrash = false else browsePath = browsePath.dropLast(1)
            submit({ it.userActivity() })
        }
        return true
    }

    private fun selectedDocument(export: Boolean, selected: Uri?) {
        val uri = selected?.takeIf { it.scheme == "content" }
        if (export) backupDestination = uri else restoreSource = uri
        documentNotice = if (uri == null) "Selección cancelada o no válida. No se transfirieron datos." else "Documento seleccionado. Reanuda tu sesión si está protegida y continúa con el respaldo o la restauración."
        if (visible && !busy) submit({ Unit })
    }

    private fun chooseDocument(export: Boolean) {
        try {
            if (export) backupDocumentLauncher.launch("EYRAX-respaldo-${System.currentTimeMillis()}.eyrax")
            else restoreDocumentLauncher.launch(arrayOf("application/octet-stream"))
        }
        catch (_: android.content.ActivityNotFoundException) { status.setText(R.string.document_picker_unavailable) }
    }

    private fun discardDocument(export: Boolean) {
        if (export) backupDestination = null else restoreSource = null
        documentNotice = "Selección descartada. No se borraron documentos ni se transfirieron datos."
        submit({ Unit })
    }

    private data class State(val summary: MobileSummary?, val protected: Boolean, val name: String, val files: List<String>, val pending: MobilePendingProposal? = null)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        onBackPressedDispatcher.addCallback(this, groupBack)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        window.decorView.importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
        content = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(20), dp(20), dp(20), dp(20)) }
        val scroll = ScrollView(this).apply { isFillViewport = true; addView(content) }
        val safeArea = FrameLayout(this).apply { addView(scroll, FrameLayout.LayoutParams(-1, -1)) }
        safeArea.setOnApplyWindowInsetsListener { view, insets ->
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                val bars = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.ime())
                view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            } else {
                @Suppress("DEPRECATION")
                view.setPadding(insets.systemWindowInsetLeft, insets.systemWindowInsetTop, insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
            }
            insets
        }
        setContentView(safeArea)
        render(State(null, false, "boveda.eyrax", emptyList()))
    }

    override fun onResume() {
        super.onResume()
        visible = true
        submit({ Unit })
        handler.postDelayed(privacyTick, 15000)
        if (android.os.Build.VERSION.SDK_INT < 28) handler.postDelayed(focusRepair, 1000)
    }

    // Android 8 can keep focus on a removed window after a relaunch with a dialog open; a focusability
    // change makes the window manager recompute focus. Separate frames so each change reaches it; the clear
    // always runs, even after onPause. FLAG_SECURE is untouched.
    private val focusRepair = Runnable {
        if (visible && dialogs.isEmpty() && !hasWindowFocus()) {
            window.addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE)
            handler.postDelayed({ window.clearFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE) }, 100)
        }
    }

    override fun onPause() {
        visible = false
        updateBackHandling(false)
        generation.incrementAndGet()
        busy = false
        handler.removeCallbacks(privacyTick)
        handler.removeCallbacks(focusRepair)
        clearSensitive()
        clearFields(content)
        buttons.clear()
        secrets.clear()
        searchQuery = ""
        browsePath = emptyList()
        showingTrash = false
        selected = null
        proposalContext = null
        content.removeAllViews()
        text(content, "EYRAX · Sesión oculta", 22f)
        app.worker.execute { runCatching { app.protect() } }
        super.onPause()
    }

    private val privacyTick = object : Runnable {
        override fun run() {
            if (!visible) return
            if (!busy) {
                val ticket = generation.get()
                app.worker.execute {
                    val protected = runCatching { app.vault.isProtected() }.getOrDefault(true)
                    if (protected) runOnUiThread {
                        if (visible && ticket == generation.get()) { clearSensitive(); submit({ Unit }) }
                    }
                }
            }
            handler.postDelayed(this, 15000)
        }
    }

    private fun snapshot(vault: MobileVault): State {
        val protected = vault.isProtected()
        val summary = if (!protected && vault.isOpen()) vault.summary() else null
        val files = app.noBackupFilesDir.listFiles()?.filter { it.isFile && it.name.endsWith(".eyrax") }?.map { it.name }?.sorted().orEmpty()
        return State(summary, protected, app.currentName, files, if (summary != null) vault.pendingProposal() else null)
    }

    private fun <T> submit(operation: (MobileVault) -> T, cleanup: () -> Unit = {}, success: (T) -> Unit = {}) {
        if (busy || !visible) { cleanup(); return }
        busy = true
        val ticket = generation.incrementAndGet()
        buttons.forEach { it.isEnabled = false }
        status.setText(R.string.processing)
        app.worker.execute {
            var pendingSecret: Any? = null
            try {
                if (ticket != generation.get()) return@execute
                app.completeProtection()
                val result = operation(app.vault)
                pendingSecret = if (result is ByteArray || result is MobileTotpCode) result else null
                val state = snapshot(app.vault)
                runOnUiThread {
                    try {
                        if (visible && ticket == generation.get()) {
                            busy = false
                            render(state)
                            success(result)
                        }
                    } finally { wipeResult(result) }
                }
                pendingSecret = null
            } catch (failure: Exception) {
                wipeResult(pendingSecret)
                val state = runCatching { snapshot(app.vault) }.getOrNull()
                runOnUiThread {
                    if (visible && ticket == generation.get()) {
                        busy = false
                        render(state ?: State(null, true, "", emptyList()))
                        status.text = when (failure) {
                            is MobileException.Operation -> failure.reason
                            is MobileException.InvalidPath -> getString(R.string.invalid_file)
                            is MobileException.Unavailable -> getString(R.string.unavailable)
                            else -> getString(R.string.operation_failed)
                        }
                    }
                }
            } finally { cleanup() }
        }
    }

    private fun wipeResult(result: Any?) {
        when (result) {
            is ByteArray -> result.fill(0)
            is MobileTotpCode -> result.value.fill(0)
        }
    }

    private fun render(state: State) {
        if (state.summary == null) { searchQuery = ""; browsePath = emptyList(); selected = null; showingTrash = false }
        updateBackHandling(state.summary != null && state.pending == null && (showingTrash || browsePath.isNotEmpty()))
        proposalContext = state.pending?.let { pending -> state.summary?.entries?.find { it.id == pending.entryId }?.let { pending to it } }
        secrets.forEach { it.text.clear() }; secrets.clear(); buttons.clear(); content.removeAllViews()
        text(content, "EYRAX", 30f)
        text(content, "Password Studio · Solo datos ficticios", 14f)
        status = text(content, when {
            state.protected -> "Sesión protegida. Reanuda con tu frase maestra."
            state.summary == null -> "Tu bóveda local está bloqueada."
            state.summary.dirty -> "Revisión ${state.summary.revision} · Cambios sin guardar"
            else -> "Revisión ${state.summary.revision} · Copia guardada"
        }, 16f).apply { accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE }
        documentNotice?.let { text(content, it, 14f) }
        if (state.summary == null) {
            val name = field(content, "Nombre de archivo", false, state.name, 80).apply { isEnabled = !state.protected }
            val master = field(content, "Frase maestra", true)
            val repeat = if (!state.protected) field(content, "Repite la frase solo para crear", true) else null
            button(content, if (state.protected) "Reanudar sesión" else "Abrir bóveda") {
                val key = master.text.toString().encodeToByteArray()
                if (!validateMasterPhrase(master, key)) { key.fill(0); return@button }
                master.text.clear(); repeat?.text?.clear()
                val file = name.text.toString()
                submit({ vault -> if (vault.isProtected()) vault.resume(key) else { vault.open(file, key); app.currentName = file } }, { key.fill(0) })
            }
            if (!state.protected) {
                button(content, if (restoreSource == null) "Seleccionar respaldo cifrado" else "Leer respaldo seleccionado") {
                    master.text.clear(); repeat?.text?.clear()
                    val source = restoreSource
                    if (source == null) chooseDocument(false)
                    else submit({ EncryptedDocuments.read(contentResolver, source) }, success = { restoreDialog(it.copyOf()) })
                }
                if (restoreSource != null) {
                    button(content, "Cambiar respaldo seleccionado") { chooseDocument(false) }
                    button(content, "Descartar respaldo seleccionado") { discardDocument(false) }
                }
                button(content, "Crear bóveda vacía") {
                    val key = master.text.toString().encodeToByteArray()
                    if (!validateMasterPhrase(master, key)) { key.fill(0); return@button }
                    val confirmation = repeat!!.text.toString().encodeToByteArray()
                    master.text.clear(); repeat.text.clear()
                    if (!key.contentEquals(confirmation)) { key.fill(0); confirmation.fill(0); status.setText(R.string.phrases_mismatch); return@button }
                    confirmation.fill(0)
                    val file = name.text.toString()
                    submit({ vault -> vault.create(file, key); app.currentName = file }, { key.fill(0) })
                }
                if (state.files.isNotEmpty()) {
                    text(content, "Copias guardadas en este dispositivo", 16f)
                    state.files.forEach { file -> button(content, file) { name.setText(file); master.requestFocus() } }
                }
            } else button(content, "Descartar sesión protegida") {
                confirmDiscard { submit({ it.lock(true) }) }
            }
            text(content, "Usa una frase larga de varias palabras. La bóveda se guarda como archivo privado en este dispositivo; aparecerá en Copias guardadas. Para llevarla a otro dispositivo, exporta un respaldo cifrado. Los cambios se protegen al salir a segundo plano; guarda una copia antes de cerrar el proceso.", 14f)
            return
        }
        val summary = state.summary
        if (state.pending != null) {
            text(content, "Hay una propuesta pendiente. La contraseña vigente todavía no ha cambiado.", 16f)
            button(content, "Revisar propuesta pendiente") { submit({ it.pendingProposalPassword() }, success = { secretDialog(it, true) }) }
            button(content, "Consultar contraseña vigente") { submit({ it.reveal(state.pending.entryId) }, success = { secretDialog(it, false) }) }
            button(content, "Bloquear") { confirmDiscard { submit({ it.lock(true) }) } }
            text(content, "Confirma o descarta la propuesta antes de editar o guardar otra copia. Si cierras el proceso, se pierde la propuesta pendiente.", 14f)
            return
        }
        if (!showingTrash) button(content, "Añadir entrada") { addDialog() }
        button(content, "Guardar copia nueva") { saveDialog(state.name) }
        button(content, "Exportar respaldo cifrado") {
            val destination = backupDestination
            if (destination == null) chooseDocument(true) else backupDialog(destination)
        }
        if (backupDestination != null) {
            button(content, "Cambiar destino del respaldo") { chooseDocument(true) }
            button(content, "Descartar destino del respaldo") { discardDocument(true) }
            text(content, "Cambiar o descartar la selección no borra documentos. Si un intento falló, conserva la bóveda original; el proveedor puede haber dejado una copia incompleta.", 14f)
        }
        button(content, "Bloquear") {
            if (summary.dirty) confirmDiscard { submit({ it.lock(true) }) } else submit({ it.lock(false) })
        }
        if (showingTrash) {
            button(content, "Volver a cuentas") { navigateUp() }
            text(content, "Papelera · ${summary.trash.size}", 18f)
            text(content, "Las entradas conservan sus datos cifrados. Restaurar las devuelve a su ubicación original. Guarda una copia para conservar los cambios.", 14f)
            if (summary.trash.isEmpty()) text(content, "La papelera está vacía.", 16f)
            summary.trash.forEach { entry ->
                val card = column().apply { setBackgroundColor(0xffedf5f1.toInt()) }
                content.addView(card, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(12) })
                text(card, entry.title, 18f)
                text(card, "${entry.username}\n${entry.url}\n${entry.category} › ${entry.group} › ${entry.subgroup}", 14f)
                button(card, "Restaurar entrada") {
                    submit({ vault ->
                        vault.restoreEntry(entry.id)
                        showingTrash = false; searchQuery = ""; browsePath = emptyList(); selected = entry.id
                    }, success = { status.setText(R.string.trash_restored) })
                }
                button(card, "Eliminar de esta copia") { purgeDialog(entry) }
            }
            return
        }
        button(content, "Papelera (${summary.trash.size})") { showingTrash = true; submit({ it.userActivity() }) }
        button(content, "Auditar contraseñas") { submit({ it.audit() }, success = { auditDialog(summary, it) }) }
        val query = field(content, "Buscar cuentas", false, searchQuery, 128)
        text(content, "Busca en título, usuario, sitio y ubicación. No se consultan contraseñas ni códigos.", 14f)
        button(content, "Buscar") { searchQuery = query.text.toString(); submit({ it.userActivity() }) }
        text(content, (listOf("Todas las entradas") + browsePath).joinToString(" › "), 16f)
        if (searchQuery.isNotEmpty() || browsePath.isNotEmpty()) {
            button(content, "Ver todas las entradas") { searchQuery = ""; browsePath = emptyList(); submit({ it.userActivity() }) }
        }
        if (browsePath.isNotEmpty()) button(content, "Subir un nivel") { navigateUp() }
        val levels = listOf("Categoría", "Grupo", "Subgrupo")
        EntryBrowser.children(summary.entries, searchQuery, browsePath).forEach { part ->
            button(content, "${levels[browsePath.size]}: $part") { browsePath = browsePath + part; submit({ it.userActivity() }) }
        }
        val found = EntryBrowser.filter(summary.entries, searchQuery, browsePath)
        if (found.none { it.id == selected }) selected = found.firstOrNull()?.id
        text(content, "${found.size} de ${summary.entries.size} entradas", 18f)
        if (found.isEmpty()) text(content, if (summary.entries.isEmpty()) "Todavía no hay cuentas. Añade una entrada para empezar." else "No hay cuentas que coincidan. Limpia la búsqueda o cambia de grupo.", 16f)
        found.forEach { entry ->
            button(content, (if (entry.id == selected) "✓ " else "") + entry.title + "\n" + entry.username) { selected = entry.id; submit({ it.userActivity() }) }
        }
        found.find { it.id == selected }?.let { entry ->
            text(content, entry.url.ifBlank { "Sin sitio web" }, 14f)
            text(content, "${entry.category} › ${entry.group} › ${entry.subgroup}", 14f)
            button(content, "Consultar contraseña") { submit({ it.reveal(entry.id) }, success = { secretDialog(it, false) }) }
            button(content, "Proponer contraseña") { proposeDialog(entry) }
            button(content, "Introducir contraseña manual") { replacementDialog(entry) }
            button(content, "Historial de contraseñas") { submit({ it.passwordHistory(entry.id) }, success = { historyDialog(entry, it) }) }
            button(content, if (entry.totp) "Reemplazar autenticador TOTP" else "Configurar autenticador TOTP") { configureTotpDialog(entry) }
            button(content, "Importar TOTP desde URI") { totpUriDialog(entry) }
            if (entry.totp) {
                button(content, "Consultar código TOTP") { submit({ vault -> vault.userActivity(); vault.totpAt(entry.id, currentTotpTime()) }, success = { totpDialog(entry, it) }) }
                button(content, "Quitar autenticador TOTP") { removeTotpDialog(entry) }
            }
            button(content, "Editar datos de la cuenta") { editDialog(entry) }
            button(content, "Mover a un grupo") { moveDialog(entry) }
            button(content, "Enviar a papelera") { trashDialog(entry) }
        }
    }

    private fun trashDialog(entry: MobileEntry) {
        val body = column()
        text(body, "${entry.title}\n${entry.username}\n${entry.url}", 16f)
        text(body, "La cuenta dejará de aparecer en la lista activa y podrá restaurarse desde la papelera. Las copias guardadas se conservan.", 14f)
        form("Retirar cuenta", body, "Enviar a papelera") { dialog ->
            dialog.dismiss()
            submit({ it.trashEntry(entry.id, true) }, success = { status.setText(R.string.trash_moved) })
        }
    }

    private fun purgeDialog(entry: MobileTrashEntry) {
        val body = column()
        text(body, "${entry.title}\n${entry.username}\n${entry.url}", 16f)
        text(body, "La entrada no podrá restaurarse desde la copia actual. Los archivos guardados y respaldos anteriores pueden conservarla. Esto no es un borrado físico seguro.", 14f)
        val confirmed = CheckBox(this).apply { setText(R.string.confirm_purge_entry); minHeight = dp(48) }
        body.addView(confirmed)
        val dialog = AlertDialog.Builder(this).setTitle("Eliminar de esta copia")
            .setView(ScrollView(this).apply { addView(body) }).setNegativeButton("Cancelar", null)
            .setPositiveButton("Eliminar entrada", null).create()
        track(dialog, body)
        dialog.setOnShowListener {
            val accept = dialog.getButton(AlertDialog.BUTTON_POSITIVE)
            accept.isEnabled = false
            confirmed.setOnCheckedChangeListener { _, checked -> accept.isEnabled = checked }
            accept.setOnClickListener {
                if (confirmed.isChecked) {
                    dialog.dismiss()
                    submit({ it.purgeEntry(entry.id, true) }, success = { status.setText(R.string.trash_purged) })
                }
            }
        }
        dialog.show()
    }

    private fun editDialog(entry: MobileEntry) {
        val body = column()
        text(body, "La contraseña vigente se conserva. Los cambios se guardan al crear una copia nueva.", 14f)
        val title = field(body, "Título", false, entry.title)
        val user = field(body, "Usuario", false, entry.username)
        val url = field(body, "Sitio HTTPS", false, entry.url)
        form("Editar datos", body, "Aplicar datos") { dialog ->
            val values = listOf(title, user, url).map { it.text.toString() }; dialog.dismiss()
            submit({ it.editLogin(entry.id, values[0], values[1], values[2]) })
        }
    }

    private fun moveDialog(entry: MobileEntry) {
        val body = column()
        text(body, "Escribe una categoría, un grupo y un subgrupo. Puedes usar nombres existentes o crear una ruta nueva.", 14f)
        val category = field(body, "Categoría", false, entry.category, 128)
        val group = field(body, "Grupo", false, entry.group, 128)
        val subgroup = field(body, "Subgrupo", false, entry.subgroup, 128)
        form("Organizar entrada", body, "Aplicar ubicación") { dialog ->
            val values = listOf(category, group, subgroup).map { it.text.toString() }; dialog.dismiss()
            submit({ it.moveEntry(entry.id, values[0], values[1], values[2]) })
        }
    }

    private fun addDialog() {
        val body = column()
        val title = field(body, "Título")
        val user = field(body, "Usuario")
        val url = field(body, "Sitio HTTPS")
        val password = field(body, "Contraseña ficticia", true)
        form("Añadir entrada", body, "Añadir") { dialog ->
            val values = listOf(title, user, url).map { it.text.toString() }
            val key = password.text.toString().encodeToByteArray()
            dialog.dismiss()
            submit({ it.addLogin(values[0], values[1], values[2], key) }, { key.fill(0) })
        }
    }

    private fun saveDialog(current: String) {
        val body = column()
        val name = field(body, "Nombre de la nueva copia", false, "copia-${System.currentTimeMillis()}.eyrax", 80)
        text(body, "El archivo $current se conserva. No se sobrescriben copias existentes.", 14f)
        form("Guardar copia", body, "Guardar") { dialog ->
            val file = name.text.toString(); dialog.dismiss()
            submit({ it.save(file); app.currentName = file })
        }
    }

    private fun backupDialog(destination: Uri) {
        val body = column()
        text(body, "Elige una frase de recuperación independiente y consérvala aparte. La sesión se protegerá antes de escribir y verificar el documento. Si falla, puede quedar un archivo incompleto; conserva la bóveda original.", 14f)
        val recovery = field(body, "Frase de recuperación", true)
        val repeat = field(body, "Repite la frase de recuperación", true)
        val error = text(body, "", 14f)
        form("Exportar respaldo cifrado", body, "Cifrar y exportar") { dialog ->
            val key = recovery.text.toString().encodeToByteArray()
            val confirmation = repeat.text.toString().encodeToByteArray()
            if (!key.contentEquals(confirmation)) {
                key.fill(0); confirmation.fill(0); error.text = getString(R.string.phrases_mismatch); return@form
            }
            confirmation.fill(0); dialog.dismiss()
            submit({ vault ->
                val bytes = try { vault.exportBackup(key) } finally { key.fill(0) }
                vault.suspend()
                EncryptedDocuments.writeVerified(contentResolver, destination, bytes)
                backupDestination = null
                documentNotice = "Respaldo cifrado escrito y verificado. Los cambios de la bóveda siguen sin guardarse si estaban pendientes."
            }, { key.fill(0) })
        }
    }

    private fun restoreDialog(bytes: ByteArray) {
        val body = column()
        text(body, "Se autenticará el respaldo antes de crear una copia privada nueva. Los archivos existentes se conservan. Usa una frase maestra nueva para la copia restaurada.", 14f)
        val name = field(body, "Nombre de la copia restaurada", false, "restaurada-${System.currentTimeMillis()}.eyrax", 80)
        val recovery = field(body, "Frase de recuperación", true)
        val master = field(body, "Nueva frase maestra", true)
        val repeat = field(body, "Repite la nueva frase maestra", true)
        val error = text(body, "", 14f)
        form("Restaurar respaldo", body, "Autenticar y restaurar") { dialog ->
            val key = recovery.text.toString().encodeToByteArray()
            val newMaster = master.text.toString().encodeToByteArray()
            val confirmation = repeat.text.toString().encodeToByteArray()
            if (!newMaster.contentEquals(confirmation)) {
                key.fill(0); newMaster.fill(0); confirmation.fill(0); error.text = getString(R.string.phrases_mismatch); return@form
            }
            confirmation.fill(0)
            val file = name.text.toString(); dialog.dismiss()
            submit({ vault ->
                vault.restoreBackup(bytes, file, key, newMaster)
                app.currentName = file
                restoreSource = null
                documentNotice = "Respaldo autenticado y restaurado en una copia nueva."
            }, { key.fill(0); newMaster.fill(0) })
        }
    }

    private fun currentTotpTime(): ULong {
        val now = System.currentTimeMillis() / 1000
        check(now >= 0) { "Revisa la hora del dispositivo." }
        return now.toULong()
    }

    private fun configureTotpDialog(entry: MobileEntry) {
        val body = column()
        text(body, "${entry.title}\n${entry.username}\n${entry.url}", 16f)
        text(body, "Introduce todos los datos del servicio. Esto guarda o reemplaza el autenticador de esta cuenta en la bóveda; no activa el segundo factor en el sitio. Usa únicamente una semilla ficticia durante las pruebas.", 14f)
        val seed = field(body, "Semilla Base32 ficticia", true, limit = 205)
        text(body, "Sin espacios ni relleno (=). La semilla no se mostrará al volver a abrir este formulario.", 14f)
        fun choice(label: String, values: Array<String>): Spinner {
            val caption = text(body, label, 14f)
            return Spinner(this).apply {
                id = View.generateViewId(); caption.labelFor = id; tag = label
                isSaveEnabled = false; minimumHeight = dp(48)
                adapter = ArrayAdapter(this@MainActivity, android.R.layout.simple_spinner_dropdown_item, values)
                body.addView(this)
            }
        }
        val algorithm = choice("Algoritmo TOTP", arrayOf("SHA1", "SHA256", "SHA512"))
        val digits = choice("Dígitos TOTP", arrayOf("6", "8"))
        val period = choice("Periodo TOTP", arrayOf("30", "15", "60"))
        val confirmed = CheckBox(this).apply { setText(R.string.confirm_totp_configuration); minHeight = dp(48) }; body.addView(confirmed)
        val dialog = AlertDialog.Builder(this).setTitle("Configurar TOTP").setView(ScrollView(this).apply { addView(body) })
            .setNegativeButton("Cancelar", null).setPositiveButton("Guardar TOTP", null).create()
        seed.addTextChangedListener(object : android.text.TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) { confirmed.isChecked = false }
            override fun afterTextChanged(s: android.text.Editable?) {}
        })
        listOf(algorithm, digits, period).forEach { spinner -> spinner.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) { confirmed.isChecked = false }
            override fun onNothingSelected(parent: AdapterView<*>?) { confirmed.isChecked = false }
        } }
        track(dialog, body)
        dialog.setOnShowListener {
            val accept = dialog.getButton(AlertDialog.BUTTON_POSITIVE); accept.isEnabled = false
            confirmed.setOnCheckedChangeListener { _, checked -> accept.isEnabled = checked }
            accept.setOnClickListener {
                if (confirmed.isChecked) {
                    val key = seed.text.toString().encodeToByteArray()
                    val selectedAlgorithm = algorithm.selectedItem.toString()
                    val selectedDigits = digits.selectedItem.toString().toUInt()
                    val selectedPeriod = period.selectedItem.toString().toUInt()
                    dialog.dismiss()
                    submit({ it.configureTotp(entry.id, key, selectedAlgorithm, selectedDigits, selectedPeriod, true) }, { key.fill(0) }, success = { status.setText(R.string.totp_configured) })
                }
            }
        }
        dialog.show()
    }

    // Bytes are built and wiped on the worker; the String itself can't be wiped, same as the seed field.
    private fun <T> withUri(uri: String, use: (ByteArray) -> T): T {
        val bytes = uri.encodeToByteArray()
        try { return use(bytes) } finally { bytes.fill(0) }
    }

    private fun totpUriDialog(entry: MobileEntry) {
        val body = column()
        text(body, "${entry.title}\n${entry.username}\n${entry.url}", 16f)
        text(body, "Pega un URI otpauth://totp/… del servicio. Primero se revisan sus datos; nada se guarda hasta que confirmes. Usa únicamente datos ficticios durante las pruebas.", 14f)
        val uri = field(body, "URI otpauth", true, limit = 2048)
        form("Importar TOTP desde URI", body, "Revisar URI") { dialog ->
            val value = uri.text.toString(); dialog.dismiss()
            submit({ vault -> withUri(value) { vault.reviewTotpUri(entry.id, it) } }, success = { totpUriReviewDialog(entry, value, it) })
        }
    }

    private fun totpUriReviewDialog(entry: MobileEntry, uri: String, review: MobileTotpUriReview) {
        val body = column()
        text(body, "${entry.title}\n${entry.username}\n${entry.url}", 16f)
        text(body, getString(R.string.totp_uri_review, review.issuer.ifBlank { "—" }, review.account.ifBlank { "—" }, review.algorithm, review.digits.toString(), review.period.toString()), 16f)
        text(body, "Proveedor y cuenta los escribe quien generó el URI. Comprueba que corresponden a esta cuenta. Guardar reemplaza el autenticador actual de esta entrada.", 14f)
        val confirmed = CheckBox(this).apply { setText(R.string.confirm_totp_configuration); minHeight = dp(48) }; body.addView(confirmed)
        val dialog = AlertDialog.Builder(this).setTitle("Revisar TOTP").setView(ScrollView(this).apply { addView(body) })
            .setNegativeButton("Cancelar", null).setPositiveButton("Guardar TOTP", null).create()
        track(dialog, body)
        dialog.setOnShowListener {
            val accept = dialog.getButton(AlertDialog.BUTTON_POSITIVE); accept.isEnabled = false
            confirmed.setOnCheckedChangeListener { _, checked -> accept.isEnabled = checked }
            accept.setOnClickListener {
                if (confirmed.isChecked) {
                    dialog.dismiss()
                    submit({ vault -> withUri(uri) { vault.configureTotpUri(entry.id, it, true) } }, success = { status.setText(R.string.totp_configured) })
                }
            }
        }
        dialog.show()
    }

    private fun removeTotpDialog(entry: MobileEntry) {
        val body = column()
        text(body, "${entry.title}\n${entry.username}\n${entry.url}", 16f)
        text(body, "Solo retira el autenticador de esta copia. No desactiva el segundo factor del sitio ni elimina respaldos anteriores. Conserva otro método de acceso al servicio.", 14f)
        val confirmed = CheckBox(this).apply { setText(R.string.confirm_totp_removal); minHeight = dp(48) }; body.addView(confirmed)
        val dialog = AlertDialog.Builder(this).setTitle("Retirar TOTP").setView(ScrollView(this).apply { addView(body) })
            .setNegativeButton("Cancelar", null).setPositiveButton("Retirar autenticador", null).create()
        track(dialog, body)
        dialog.setOnShowListener {
            val accept = dialog.getButton(AlertDialog.BUTTON_POSITIVE); accept.isEnabled = false
            confirmed.setOnCheckedChangeListener { _, checked -> accept.isEnabled = checked }
            accept.setOnClickListener { if (confirmed.isChecked) { dialog.dismiss(); submit({ it.removeTotp(entry.id, true) }, success = { status.setText(R.string.totp_removed) }) } }
        }
        dialog.show()
    }

    private fun totpDialog(entry: MobileEntry, initial: MobileTotpCode) {
        val body = column()
        text(body, "${entry.title}\n${entry.username}\n${entry.url}", 16f)
        text(body, "El código depende de la hora del dispositivo. Usa la hora automática indicada por tu servicio. Los códigos se actualizan sin prolongar el desbloqueo por inactividad.", 14f)
        val value = field(body, "Código TOTP", true).apply { isFocusable = false; isLongClickable = false; setTextIsSelectable(false) }
        val countdown = text(body, "", 16f)
        body.addView(CheckBox(this).apply {
            setText(R.string.show_totp_code); minHeight = dp(48)
            setOnCheckedChangeListener { _, shown -> value.transformationMethod = if (shown) null else PasswordTransformationMethod.getInstance() }
        })
        val dialog = AlertDialog.Builder(this).setTitle("Autenticador TOTP").setView(ScrollView(this).apply { addView(body) }).setPositiveButton("Cerrar", null).create()
        var generatedAt = initial.generatedAt
        var lifetime = initial.secondsRemaining
        var refreshing = false
        fun present(code: MobileTotpCode) {
            generatedAt = code.generatedAt; lifetime = code.secondsRemaining
            if (TotpCountdown.remaining(generatedAt, lifetime, System.currentTimeMillis() / 1000) > 0) value.setText(code.value.decodeToString()) else value.text.clear()
        }
        present(initial)
        val tick = object : Runnable {
            override fun run() {
                if (!visible || !dialog.isShowing) return
                val remaining = TotpCountdown.remaining(generatedAt, lifetime, System.currentTimeMillis() / 1000)
                val message = if (remaining > 0) "Validez restante: $remaining s" else "Actualizando código…"
                if (countdown.text.toString() != message) countdown.text = message
                if (remaining == 0) {
                    value.text.clear()
                    if (!refreshing && !busy) {
                        refreshing = true
                        val ticket = generation.get()
                        app.worker.execute {
                            var response: MobileTotpCode? = null
                            try {
                                if (ticket != generation.get()) return@execute
                                app.completeProtection()
                                val next = app.vault.totpAt(entry.id, currentTotpTime()); response = next
                                runOnUiThread {
                                    try { if (visible && dialog.isShowing && ticket == generation.get()) present(next) }
                                    finally { next.value.fill(0); refreshing = false }
                                }
                                response = null
                            } catch (_: Exception) {
                                runOnUiThread { refreshing = false; if (visible && dialog.isShowing && ticket == generation.get()) { dialog.dismiss(); submit({ Unit }) } }
                            } finally { response?.value?.fill(0) }
                        }
                    }
                }
                handler.postDelayed(this, 250)
            }
        }
        track(dialog, body) { handler.removeCallbacks(tick) }
        dialog.show()
        handler.post(tick)
    }

    private fun auditDialog(summary: MobileSummary, findings: List<MobileAuditFinding>) {
        val body = column()
        text(body, resources.getQuantityString(R.plurals.audit_accounts, findings.size, findings.size), 18f)
        text(body, "Revisa contraseñas de menos de 15 caracteres y repetidas entre cuentas activas. No consulta Internet ni comprueba filtraciones; estos criterios no garantizan la seguridad de una contraseña.", 14f)
        val dialog = AlertDialog.Builder(this).setTitle("Auditoría local")
            .setView(ScrollView(this).apply { addView(body) }).setPositiveButton("Cerrar", null).create()
        if (findings.isEmpty()) text(body, "No se encontraron contraseñas cortas ni repetidas.", 16f)
        findings.forEach { finding ->
            val entry = summary.entries.find { it.id == finding.id } ?: return@forEach
            val card = column()
            body.addView(card)
            text(card, entry.title, 18f)
            text(card, "${entry.username}\n${entry.url}\n${entry.category} › ${entry.group} › ${entry.subgroup}", 14f)
            if (finding.short) text(card, "Menos de 15 caracteres", 16f)
            if (finding.reused) text(card, "Repetida en otra cuenta", 16f)
            button(card, "Revisar ${entry.title}") {
                dialog.dismiss()
                searchQuery = ""; browsePath = emptyList(); showingTrash = false; selected = entry.id
                submit({ it.userActivity() })
            }.contentDescription = "Revisar ${entry.title}, ${entry.username}, ${entry.url}"
        }
        track(dialog, body)
        dialog.show()
    }

    private fun replacementDialog(entry: MobileEntry) {
        val body = column()
        text(body, "${entry.title}\n${entry.username}\n${entry.url}", 16f)
        text(body, "Introduce una contraseña ficticia. Prepararla no cambia la contraseña vigente; tendrás que revisar y confirmar que la cambiaste en el sitio.", 14f)
        val password = field(body, "Nueva contraseña ficticia", true)
        val repeat = field(body, "Repite la nueva contraseña", true)
        val error = text(body, "", 14f)
        form("Cambio manual", body, "Preparar propuesta") { dialog ->
            val key = password.text.toString().encodeToByteArray()
            val confirmation = repeat.text.toString().encodeToByteArray()
            if (!key.contentEquals(confirmation)) {
                key.fill(0); confirmation.fill(0); error.text = getString(R.string.passwords_mismatch); return@form
            }
            confirmation.fill(0); dialog.dismiss()
            submit({ it.proposeReplacement(entry.id, key) }, { key.fill(0) }, success = { secretDialog(it, true) })
        }
    }

    private fun historyDialog(entry: MobileEntry, revisions: List<ULong>) {
        val body = column()
        text(body, "${entry.title}\n${entry.username}\n${entry.url}", 16f)
        text(body, "Se conservan hasta 20 versiones anteriores en la bóveda cifrada. Cada revisión indica cuándo fue sustituida. Elegir una prepara una propuesta; solo se aplica después de confirmar el cambio en el sitio.", 14f)
        val dialog = AlertDialog.Builder(this).setTitle("Historial de contraseñas")
            .setView(ScrollView(this).apply { addView(body) }).setPositiveButton("Cerrar", null).create()
        if (revisions.isEmpty()) text(body, "No hay versiones anteriores.", 16f)
        revisions.asReversed().forEach { revision ->
            button(body, "Proponer versión de revisión $revision") {
                dialog.dismiss()
                submit({ it.proposeHistory(entry.id, revision) }, success = { secretDialog(it, true) })
            }
        }
        track(dialog, body)
        dialog.show()
    }

    private fun proposeDialog(entry: MobileEntry) {
        val body = column()
        text(body, "Las referencias ayudan a recordar; la seguridad procede del azar del sistema.", 14f)
        val refs = (1..3).map { field(body, "Referencia $it", false, "", 128) }
        val length = field(body, "Longitud (20 a 64)", false, entry.generatorLength.toString(), 2).apply { inputType = InputType.TYPE_CLASS_NUMBER }
        val symbols = CheckBox(this).apply { setText(R.string.allow_symbols); isChecked = entry.generatorSymbols; minHeight = dp(48) }; body.addView(symbols)
        form("Proponer un cambio", body, "Generar propuesta") { dialog ->
            val size = length.text.toString().toUIntOrNull()
            if (size == null || size !in 20u..64u || refs.any { it.text.isBlank() }) { status.setText(R.string.references_error); return@form }
            val references = refs.map { it.text.toString() }; val allowSymbols = symbols.isChecked; dialog.dismiss()
            submit({ it.propose(entry.id, references, size, allowSymbols) }, success = { secretDialog(it, true) })
        }
    }

    private fun secretDialog(bytes: ByteArray, proposal: Boolean) {
        val body = column()
        if (proposal) {
            val (pending, entry) = proposalContext ?: return
            text(body, "${entry.title}\n${entry.username}\n${entry.url}\nRevisión ${pending.revision}", 16f)
            text(body, "Puedes cambiar de aplicación: la propuesta queda cifrada en memoria y se recupera con tu frase. Confirma solo después de cambiarla en el sitio. Usa datos ficticios durante las pruebas.", 14f)
        }
        val value = field(body, if (proposal) "Propuesta pendiente" else "Contraseña", true).apply {
            setText(bytes.decodeToString()); isFocusable = false; isLongClickable = false; setTextIsSelectable(false)
        }
        body.addView(CheckBox(this).apply {
            setText(R.string.show_password); minHeight = dp(48)
            setOnCheckedChangeListener { _, shown -> value.transformationMethod = if (shown) null else PasswordTransformationMethod.getInstance() }
        })
        val confirmed = CheckBox(this).apply { setText(R.string.confirm_changed); minHeight = dp(48) }
        if (proposal) body.addView(confirmed)
        val dialog = AlertDialog.Builder(this).setTitle(if (proposal) "Confirmación manual" else "Consulta privada")
            .setView(ScrollView(this).apply { addView(body) }).setNegativeButton(if (proposal) "Descartar" else "Cerrar", null)
            .apply { if (proposal) { setPositiveButton("Confirmar cambio", null); setNeutralButton("Mantener pendiente", null) } }.create()
        track(dialog, body)
        dialog.setOnShowListener {
            if (proposal) {
                dialog.getButton(AlertDialog.BUTTON_NEGATIVE).setOnClickListener { dialog.dismiss(); submit({ it.finish(false) }) }
                val accept = dialog.getButton(AlertDialog.BUTTON_POSITIVE)
                accept.isEnabled = false
                confirmed.setOnCheckedChangeListener { _, checked -> accept.isEnabled = checked }
                accept.setOnClickListener {
                    if (confirmed.isChecked) { dialog.dismiss(); submit({ it.finish(true) }) }
                }
            }
        }
        dialog.show()
    }

    private fun confirmDiscard(action: () -> Unit) {
        val body = column(); text(body, "¿Descartar los cambios y propuestas que aún no guardaste? Las copias existentes se conservan.", 16f)
        form("Cambios sin guardar", body, "Descartar cambios") { dialog -> dialog.dismiss(); action() }
    }

    private fun form(title: String, body: LinearLayout, positive: String, action: (AlertDialog) -> Unit) {
        val dialog = AlertDialog.Builder(this).setTitle(title).setView(ScrollView(this).apply { addView(body) })
            .setNegativeButton("Cancelar", null).setPositiveButton(positive, null).create()
        track(dialog, body)
        dialog.setOnShowListener { dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener { action(dialog) } }
        dialog.show()
    }

    private fun track(dialog: AlertDialog, body: View, closed: () -> Unit = {}) {
        dialog.window?.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        dialog.window?.decorView?.importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
        dialogs.add(dialog)
        dialog.setOnDismissListener { clearFields(body); dialogs.remove(dialog); closed() }
    }

    private fun clearFields(view: View) {
        if (view is EditText) { view.text.clear(); secrets.remove(view) }
        if (view is ViewGroup) for (index in 0 until view.childCount) clearFields(view.getChildAt(index))
    }

    private fun clearSensitive() {
        secrets.toList().forEach { it.text.clear() }
        dialogs.toList().forEach { it.dismiss() }
    }

    private fun column() = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(20), dp(12), dp(20), dp(12)) }
    private fun text(parent: LinearLayout, value: String, size: Float): TextView = TextView(this).apply {
        text = value; textSize = size; setTextColor(0xff17342e.toInt()); setPadding(0, dp(8), 0, dp(8)); parent.addView(this)
    }
    private fun validateMasterPhrase(input: EditText, key: ByteArray): Boolean {
        val error = masterPhraseError(key.size) ?: return true
        input.error = getString(if (error == MasterPhraseError.TOO_SHORT) R.string.master_too_short else R.string.master_too_long)
        input.requestFocus()
        return false
    }

    private fun field(parent: LinearLayout, label: String, secret: Boolean = false, value: String = "", limit: Int = 1024): EditText {
        val caption = text(parent, label, 14f)
        return EditText(this).apply {
            id = View.generateViewId(); caption.labelFor = id
            tag = label
            inputType = InputType.TYPE_CLASS_TEXT or (if (secret) InputType.TYPE_TEXT_VARIATION_PASSWORD else InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS)
            imeOptions = EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING
            importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO
            isSaveEnabled = false; filters = arrayOf(InputFilter.LengthFilter(limit)); setText(value)
            minHeight = dp(48); parent.addView(this)
            if (secret) secrets.add(this)
        }
    }
    private fun button(parent: LinearLayout, label: String, action: () -> Unit): Button = Button(this).apply {
        text = label; isAllCaps = false; minHeight = dp(48); setOnClickListener { if (!busy) action() }
        parent.addView(this, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(8) }); buttons.add(this)
    }
    private fun dp(value: Int) = (value * resources.displayMetrics.density).toInt()
}
