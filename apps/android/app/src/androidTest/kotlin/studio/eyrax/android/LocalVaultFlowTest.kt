package studio.eyrax.android

import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.os.Build
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.EditText
import android.widget.TextView
import androidx.lifecycle.Lifecycle
import androidx.test.core.app.ActivityScenario
import androidx.test.espresso.Espresso.*
import androidx.test.espresso.UiController
import androidx.test.espresso.ViewAction
import androidx.test.espresso.action.ViewActions.*
import androidx.test.espresso.assertion.ViewAssertions.matches
import androidx.test.espresso.assertion.ViewAssertions.doesNotExist
import androidx.test.espresso.matcher.ViewMatchers.*
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.hamcrest.Matcher
import org.hamcrest.Matchers.`is`
import org.hamcrest.Matchers.not
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith

/** Exercises only synthetic data on an isolated emulator, never a personal phone. */
@RunWith(AndroidJUnit4::class)
class LocalVaultFlowTest {
    @Suppress("DEPRECATION")
    private fun taskIdentity(task: android.app.ActivityManager.AppTask): Int {
        val info = task.taskInfo
        return if (Build.VERSION.SDK_INT >= 29) info.taskId else info.id
    }

    private fun focusedRoot() = object : org.hamcrest.TypeSafeMatcher<androidx.test.espresso.Root>() {
        override fun describeTo(description: org.hamcrest.Description) { description.appendText("the focused window containing the TOTP selector") }
        override fun matchesSafely(root: androidx.test.espresso.Root) = root.decorView.hasWindowFocus()
    }

    private fun referenceTotp(epochSeconds: Long): String {
        val mac = javax.crypto.Mac.getInstance("HmacSHA1")
        mac.init(javax.crypto.spec.SecretKeySpec("12345678901234567890".encodeToByteArray(), "HmacSHA1"))
        val digest = mac.doFinal(java.nio.ByteBuffer.allocate(8).putLong(epochSeconds / 15).array())
        val offset = digest.last().toInt() and 15
        val number = java.nio.ByteBuffer.wrap(digest, offset, 4).int and 0x7fffffff
        return (number % 100000000).toString().padStart(8, '0')
    }

    private fun assertCurrentTotp(): String {
        var captured = ""
        field("Código TOTP").check { view, missing ->
            if (missing != null) throw missing
            val input = view as EditText
            captured = input.text.toString()
            val now = System.currentTimeMillis() / 1000
            assertTrue("Code must match an independent platform HMAC reference", captured == referenceTotp(now) || captured == referenceTotp(now - 1))
            assertTrue(input.transformationMethod != null)
            assertFalse(input.isSaveEnabled)
            assertTrue((input.rootView.layoutParams as WindowManager.LayoutParams).flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
        }
        return captured
    }

    @Test
    fun totpConfigurationRefreshPrivacyAndConfirmedRemoval() {
        assertTrue("Synthetic emulator only", Build.HARDWARE == "ranchu" || Build.HARDWARE == "goldfish")
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val app = context.applicationContext as VaultApplication
        app.worker.submit { app.vault.lock(true) }.get()
        val master = "frase-ficticia-totp-android"
        val seed = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"
        val stamp = System.nanoTime().toString()
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            waitFor("Crear bóveda vacía")
            enter("Nombre de archivo", "totp-$stamp.eyrax")
            enter("Frase maestra", master)
            enter("Repite la frase solo para crear", master)
            click("Crear bóveda vacía")
            waitFor("Añadir entrada")
            click("Añadir entrada")
            enter("Título", "Cuenta TOTP")
            enter("Usuario", "demo")
            enter("Sitio HTTPS", "https://example.invalid")
            enter("Contraseña ficticia", "ficticia-totp-sin-cambiar")
            click("Añadir")
            waitFor("Configurar autenticador TOTP")
            click("Configurar autenticador TOTP")
            onView(withText("Guardar TOTP")).check(matches(not(isEnabled())))
            enter("Semilla Base32 ficticia", "AAAA")
            click("He revisado los datos del autenticador.")
            click("Guardar TOTP")
            waitFor("semilla Base32")
            click("Configurar autenticador TOTP")
            enter("Semilla Base32 ficticia", seed)
            assertSecret("Semilla Base32 ficticia", seed)
            click("He revisado los datos del autenticador.")
            field("Dígitos TOTP").perform(scrollControl(), click())
            onData(`is`("8")).inRoot(focusedRoot()).perform(click())
            onView(withText("Guardar TOTP")).check(matches(not(isEnabled())))
            field("Periodo TOTP").perform(scrollControl(), click())
            onData(`is`("15")).inRoot(focusedRoot()).perform(click())
            click("He revisado los datos del autenticador.")
            click("Guardar TOTP")
            waitFor("Autenticador guardado.")
            click("Guardar copia nueva")
            val saved = "totp-configurada-$stamp.eyrax"
            enter("Nombre de la nueva copia", saved)
            click("Guardar")
            waitFor("Copia guardada")
            val bytes = context.noBackupFilesDir.resolve(saved).readBytes()
            click("Consultar código TOTP")
            waitFor("Validez restante:")
            val first = assertCurrentTotp()
            onView(isRoot()).perform(object : ViewAction {
                override fun getConstraints(): Matcher<View> = isRoot()
                override fun getDescription() = "wait for the public synthetic TOTP to refresh"
                override fun perform(ui: UiController, view: View) {
                    val until = android.os.SystemClock.uptimeMillis() + 18000
                    while (android.os.SystemClock.uptimeMillis() < until) {
                        val code = descendants(view).filterIsInstance<EditText>().find { it.tag == "Código TOTP" }?.text?.toString()
                        if (code != null && code.length == 8 && code != first) return
                        ui.loopMainThreadForAtLeast(100)
                    }
                    throw AssertionError("The synthetic TOTP did not refresh at its boundary")
                }
            })
            assertCurrentTotp()
            var oldField: EditText? = null
            field("Código TOTP").check { view, _ -> oldField = view as EditText }
            scenario.moveToState(Lifecycle.State.CREATED)
            scenario.moveToState(Lifecycle.State.RESUMED)
            waitFor("Reanudar sesión")
            scenario.onActivity { assertTrue(oldField!!.text.isEmpty()) }
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Consultar código TOTP")
            field("Código TOTP").check(doesNotExist())
            click("Reemplazar autenticador TOTP")
            field("Semilla Base32 ficticia").check(matches(withText("")))
            onView(withText("Guardar TOTP")).check(matches(not(isEnabled())))
            systemBack()
            waitFor("Consultar código TOTP")
            click("Quitar autenticador TOTP")
            onView(withText("Retirar autenticador")).check(matches(not(isEnabled())))
            click("Entiendo que debo conservar otro método de acceso.")
            systemBack()
            waitFor("Consultar código TOTP")
            click("Quitar autenticador TOTP")
            onView(withText("Retirar autenticador")).check(matches(not(isEnabled())))
            click("Entiendo que debo conservar otro método de acceso.")
            click("Retirar autenticador")
            waitFor("Autenticador retirado de esta copia.")
            onView(withText("Consultar código TOTP")).check(doesNotExist())
            click("Guardar copia nueva")
            enter("Nombre de la nueva copia", "sin-totp-$stamp.eyrax")
            click("Guardar")
            waitFor("Copia guardada")
            click("Bloquear")
            waitFor("Abrir bóveda")
            enter("Frase maestra", master)
            click("Abrir bóveda")
            waitFor("Configurar autenticador TOTP")
            onView(withText("Consultar código TOTP")).check(doesNotExist())
            click("Consultar contraseña")
            assertSecret("Contraseña", "ficticia-totp-sin-cambiar")
            click("Cerrar")
            assertArrayEquals(bytes, context.noBackupFilesDir.resolve(saved).readBytes())
            click("Bloquear")
            waitFor("Abrir bóveda")
        }
    }

    @Test
    fun totpUriIsReviewedBeforeSavingAndCancelLeavesNoAuthenticator() {
        assertTrue("Synthetic emulator only", Build.HARDWARE == "ranchu" || Build.HARDWARE == "goldfish")
        val app = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext as VaultApplication
        app.worker.submit { app.vault.lock(true) }.get()
        val master = "frase-ficticia-totp-uri-android"
        // RFC 6238 public seed with 8 digits / 15 s so referenceTotp() applies.
        val uri = "otpauth://totp/Example%3Aalice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example&digits=8&period=15"
        ActivityScenario.launch(MainActivity::class.java).use {
            waitFor("Crear bóveda vacía")
            enter("Nombre de archivo", "totp-uri-${System.nanoTime()}.eyrax")
            enter("Frase maestra", master)
            enter("Repite la frase solo para crear", master)
            click("Crear bóveda vacía")
            waitFor("Añadir entrada")
            click("Añadir entrada")
            enter("Título", "Cuenta URI")
            enter("Usuario", "alice")
            enter("Sitio HTTPS", "https://example.invalid")
            enter("Contraseña ficticia", "ficticia-uri")
            click("Añadir")
            waitFor("Importar TOTP desde URI")
            click("Importar TOTP desde URI")
            enter("URI otpauth", "otpauth://totp/x?secret=AAAA")
            click("Revisar URI")
            waitFor("Importar TOTP desde URI")
            onView(withText("Revisar TOTP")).check(doesNotExist())
            click("Importar TOTP desde URI")
            enter("URI otpauth", uri)
            assertSecret("URI otpauth", uri)
            click("Revisar URI")
            waitFor("Proveedor: Example")
            waitFor("Cuenta: alice")
            waitFor("Dígitos: 8")
            waitFor("Periodo: 15 s")
            onView(withText("Guardar TOTP")).check(matches(not(isEnabled())))
            systemBack()
            waitFor("Importar TOTP desde URI")
            onView(withText("Consultar código TOTP")).check(doesNotExist())
            click("Importar TOTP desde URI")
            enter("URI otpauth", uri)
            click("Revisar URI")
            waitFor("Proveedor: Example")
            click("He revisado los datos del autenticador.")
            click("Guardar TOTP")
            waitFor("Autenticador guardado.")
            click("Consultar código TOTP")
            waitFor("Validez restante:")
            assertCurrentTotp()
            click("Cerrar")
        }
        app.worker.submit { app.vault.lock(true) }.get()
    }

    private val reviewMaster = "frase-ficticia-totp-uri-ciclo"
    // RFC 6238 public seed with 8 digits / 15 s so referenceTotp() applies.
    private val reviewUri = "otpauth://totp/Example%3Aalice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example&digits=8&period=15"

    private fun openConfirmedUriReview() {
        click("Importar TOTP desde URI")
        enter("URI otpauth", reviewUri)
        assertSecret("URI otpauth", reviewUri)
        click("Revisar URI")
        waitFor("Proveedor: Example")
        click("He revisado los datos del autenticador.")
        onView(withText("Guardar TOTP")).check(matches(isEnabled()))
    }

    /** Own synthetic vault per case: a confirmed but unsaved review meets [event]; then the vault must still work. */
    private fun uriReviewLifecycle(cleanup: () -> Unit = {}, event: (ActivityScenario<MainActivity>) -> Unit) {
        assertTrue("Synthetic emulator only", Build.HARDWARE == "ranchu" || Build.HARDWARE == "goldfish")
        val app = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext as VaultApplication
        app.worker.submit { app.vault.lock(true) }.get()
        try {
            ActivityScenario.launch(MainActivity::class.java).use { scenario ->
                waitFor("Crear bóveda vacía")
                enter("Nombre de archivo", "totp-uri-ciclo-${System.nanoTime()}.eyrax")
                enter("Frase maestra", reviewMaster)
                enter("Repite la frase solo para crear", reviewMaster)
                click("Crear bóveda vacía")
                waitFor("Añadir entrada")
                click("Añadir entrada")
                enter("Título", "Cuenta URI ciclo")
                enter("Usuario", "alice")
                enter("Sitio HTTPS", "https://example.invalid")
                enter("Contraseña ficticia", "ficticia-uri-ciclo")
                click("Añadir")
                waitFor("Importar TOTP desde URI")
                openConfirmedUriReview()
                event(scenario)
                assertUriReviewDiscarded(scenario, reviewMaster)
                openConfirmedUriReview()
                click("Guardar TOTP")
                waitFor("Autenticador guardado.")
                click("Consultar código TOTP")
                waitFor("Validez restante:")
                assertCurrentTotp()
                click("Cerrar")
            }
        } finally {
            cleanup()
            app.worker.submit { app.vault.lock(true) }.get()
        }
    }

    /** ActivityScenario.recreate(): client-side Activity.recreate() in the same process; not process death. */
    @Test
    fun uriReviewIsDiscardedOnActivityRecreate() = uriReviewLifecycle { it.recreate() }

    /** Real configuration change through the system relaunch path. */
    @Test
    fun uriReviewIsDiscardedOnRotation() {
        val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
        uriReviewLifecycle(cleanup = {
            automation.setRotation(android.app.UiAutomation.ROTATION_FREEZE_0)
            automation.setRotation(android.app.UiAutomation.ROTATION_UNFREEZE)
        }) { scenario ->
            var before: MainActivity? = null
            scenario.onActivity { before = it }
            automation.setRotation(android.app.UiAutomation.ROTATION_FREEZE_90)
            val deadline = android.os.SystemClock.uptimeMillis() + 15000
            var current: MainActivity? = before
            while (current === before && android.os.SystemClock.uptimeMillis() < deadline) {
                android.os.SystemClock.sleep(100)
                scenario.onActivity { current = it }
            }
            assertNotSame("Rotation must relaunch the activity", before, current)
        }
    }

    /** Real launcher Home, then return to the same task. */
    @Test
    fun uriReviewIsDiscardedOnHomeAndReturn() = uriReviewLifecycle { scenario ->
        var runningTaskId = -1
        scenario.onActivity { runningTaskId = it.taskId }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val taskManager = context.getSystemService(android.content.Context.ACTIVITY_SERVICE) as android.app.ActivityManager
        val originalTask = taskManager.appTasks.single { taskIdentity(it) == runningTaskId }
        val home = InstrumentationRegistry.getInstrumentation().uiAutomation.executeShellCommand("input keyevent KEYCODE_HOME")
        android.os.ParcelFileDescriptor.AutoCloseInputStream(home).use { it.readBytes() }
        val backgroundDeadline = android.os.SystemClock.uptimeMillis() + 10000
        while (scenario.state != Lifecycle.State.CREATED && android.os.SystemClock.uptimeMillis() < backgroundDeadline) android.os.SystemClock.sleep(50)
        assertEquals("The real launcher must put the vault in the background", Lifecycle.State.CREATED, scenario.state)
        InstrumentationRegistry.getInstrumentation().waitForIdleSync()
        originalTask.moveToFront()
        val foregroundDeadline = android.os.SystemClock.uptimeMillis() + 10000
        while (scenario.state != Lifecycle.State.RESUMED && android.os.SystemClock.uptimeMillis() < foregroundDeadline) android.os.SystemClock.sleep(50)
        assertEquals("Returning to the existing task must resume the tracked activity", Lifecycle.State.RESUMED, scenario.state)
    }

    @Test
    fun localAuditIsPrivateReadOnlyAndCanOpenAnAccountOutsideTheSearch() {
        assertTrue("Synthetic emulator only", Build.HARDWARE == "ranchu" || Build.HARDWARE == "goldfish")
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val app = context.applicationContext as VaultApplication
        app.worker.submit { app.vault.lock(true) }.get()
        val stamp = System.nanoTime().toString()
        val master = "frase-ficticia-auditoria-android"
        val repeated = "ficticia123"
        val replacement = "ficticia-unica-mucho-mas-larga"
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            waitFor("Crear bóveda vacía")
            enter("Nombre de archivo", "auditoria-$stamp.eyrax")
            enter("Frase maestra", master)
            enter("Repite la frase solo para crear", master)
            click("Crear bóveda vacía")
            waitFor("Añadir entrada")
            for ((title, user) in listOf("Cuenta corta" to "demo", "Cuenta repetida" to "otro")) {
                click("Añadir entrada")
                enter("Título", title)
                enter("Usuario", user)
                enter("Sitio HTTPS", "https://example.invalid")
                enter("Contraseña ficticia", repeated)
                click("Añadir")
                waitFor("Auditar contraseñas")
            }
            click("Guardar copia nueva")
            val saved = "auditoria-guardada-$stamp.eyrax"
            enter("Nombre de la nueva copia", saved)
            click("Guardar")
            waitFor("Copia guardada")
            val originalBytes = context.noBackupFilesDir.resolve(saved).readBytes()
            enter("Buscar cuentas", "Cuenta repetida")
            click("Buscar")
            waitFor("1 de 2 entradas")
            click("Auditar contraseñas")
            waitFor("Auditoría local · 2 cuentas")
            onView(withText("Auditoría local · 2 cuentas")).check { view, missing ->
                if (missing != null) throw missing
                assertTrue((view.rootView.layoutParams as WindowManager.LayoutParams).flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
            }
            onView(withText(repeated)).check(doesNotExist())
            field("Contraseña").check(doesNotExist())
            systemBack()
            waitFor("Copia guardada")
            assertArrayEquals(originalBytes, context.noBackupFilesDir.resolve(saved).readBytes())
            click("Auditar contraseñas")
            waitFor("Auditoría local · 2 cuentas")
            scenario.moveToState(Lifecycle.State.CREATED)
            scenario.moveToState(Lifecycle.State.RESUMED)
            waitFor("Reanudar sesión")
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Auditar contraseñas")
            onView(withText("Auditoría local")).check(doesNotExist())
            enter("Buscar cuentas", "Cuenta repetida")
            click("Buscar")
            waitFor("1 de 2 entradas")
            click("Auditar contraseñas")
            waitFor("Auditoría local · 2 cuentas")
            click("Revisar Cuenta corta")
            waitFor("2 de 2 entradas")
            onView(withText("✓ Cuenta corta\ndemo")).check(matches(isEnabled()))
            click("Introducir contraseña manual")
            enter("Nueva contraseña ficticia", replacement)
            enter("Repite la nueva contraseña", replacement)
            click("Preparar propuesta")
            waitFor("Confirmación manual")
            assertSecret("Propuesta pendiente", replacement)
            onView(withText("Confirmar cambio")).check(matches(not(isEnabled())))
            click("Ya cambié esta contraseña en el sitio y confirmo guardarla.")
            click("Confirmar cambio")
            waitFor("Auditar contraseñas")
            click("Auditar contraseñas")
            waitFor("Auditoría local · 1 cuenta")
            onView(withText("Repetida en otra cuenta")).check(doesNotExist())
            waitFor("Menos de 15 caracteres")
            click("Cerrar")
            click("Cuenta repetida\notro")
            waitFor("✓ Cuenta repetida")
            click("Enviar a papelera")
            waitFor("Retirar cuenta")
            click("Enviar a papelera")
            waitFor("Entrada enviada a la papelera.")
            click("Auditar contraseñas")
            waitFor("Auditoría local · 0 cuentas")
            waitFor("No se encontraron contraseñas cortas ni repetidas.")
            click("Cerrar")
            click("Guardar copia nueva")
            enter("Nombre de la nueva copia", "auditoria-revisada-$stamp.eyrax")
            click("Guardar")
            waitFor("Copia guardada")
            click("Bloquear")
            waitFor("Abrir bóveda")
            enter("Frase maestra", master)
            click("Abrir bóveda")
            waitFor("Auditar contraseñas")
            click("Auditar contraseñas")
            waitFor("Auditoría local · 0 cuentas")
            click("Cerrar")
            assertArrayEquals(originalBytes, context.noBackupFilesDir.resolve(saved).readBytes())
            click("Bloquear")
            waitFor("Abrir bóveda")
        }
    }

    @Test
    fun manualReplacementAndHistoricalProposalNeedFreshConfirmation() {
        assertTrue("Synthetic emulator only", Build.HARDWARE == "ranchu" || Build.HARDWARE == "goldfish")
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val app = context.applicationContext as VaultApplication
        app.worker.submit { app.vault.lock(true) }.get()
        val stamp = System.nanoTime().toString()
        val master = "frase-ficticia-historial-android"
        val original = "ficticia-historial-original"
        val replacement = "ficticia-historial-manual"
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            waitFor("Crear bóveda vacía")
            enter("Nombre de archivo", "historial-$stamp.eyrax")
            enter("Frase maestra", master)
            enter("Repite la frase solo para crear", master)
            click("Crear bóveda vacía")
            waitFor("Añadir entrada")
            click("Añadir entrada")
            enter("Título", "Cuenta con historial")
            enter("Usuario", "demo")
            enter("Sitio HTTPS", "https://example.invalid")
            enter("Contraseña ficticia", original)
            click("Añadir")
            waitFor("Historial de contraseñas")
            click("Historial de contraseñas")
            waitFor("No hay versiones anteriores.")
            click("Cerrar")
            click("Introducir contraseña manual")
            enter("Nueva contraseña ficticia", replacement)
            assertSecret("Nueva contraseña ficticia", replacement)
            enter("Repite la nueva contraseña", "distinta")
            click("Preparar propuesta")
            waitFor("Las contraseñas no coinciden.")
            enter("Repite la nueva contraseña", replacement)
            click("Preparar propuesta")
            waitFor("Confirmación manual")
            assertSecret("Propuesta pendiente", replacement)
            onView(withText("Confirmar cambio")).check(matches(not(isEnabled())))
            click("Ya cambié esta contraseña en el sitio y confirmo guardarla.")
            systemBack()
            waitFor("Revisar propuesta pendiente")
            click("Consultar contraseña vigente")
            assertSecret("Contraseña", original)
            click("Cerrar")
            scenario.moveToState(Lifecycle.State.CREATED)
            scenario.moveToState(Lifecycle.State.RESUMED)
            waitFor("Reanudar sesión")
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Revisar propuesta pendiente")
            click("Revisar propuesta pendiente")
            assertSecret("Propuesta pendiente", replacement)
            onView(withText("Confirmar cambio")).check(matches(not(isEnabled())))
            click("Ya cambié esta contraseña en el sitio y confirmo guardarla.")
            click("Confirmar cambio")
            waitFor("Historial de contraseñas")
            click("Historial de contraseñas")
            waitFor("Proponer versión de revisión 2")
            click("Proponer versión de revisión 2")
            assertSecret("Propuesta pendiente", original)
            click("Descartar")
            waitFor("Consultar contraseña")
            click("Consultar contraseña")
            assertSecret("Contraseña", replacement)
            click("Cerrar")
            click("Historial de contraseñas")
            click("Proponer versión de revisión 2")
            assertSecret("Propuesta pendiente", original)
            click("Ya cambié esta contraseña en el sitio y confirmo guardarla.")
            click("Confirmar cambio")
            waitFor("Guardar copia nueva")
            click("Guardar copia nueva")
            enter("Nombre de la nueva copia", "historial-confirmado-$stamp.eyrax")
            click("Guardar")
            waitFor("Copia guardada")
            click("Bloquear")
            waitFor("Abrir bóveda")
            enter("Frase maestra", master)
            click("Abrir bóveda")
            waitFor("Consultar contraseña")
            click("Consultar contraseña")
            assertSecret("Contraseña", original)
            click("Cerrar")
            click("Historial de contraseñas")
            waitFor("Proponer versión de revisión 2")
            waitFor("Proponer versión de revisión 3")
            click("Cerrar")
            click("Bloquear")
            waitFor("Abrir bóveda")
        }
    }

    private fun unavailableDocument(scenario: ActivityScenario<MainActivity>, export: Boolean) {
        scenario.onActivity { activity ->
            val callback = MainActivity::class.java.getDeclaredMethod("selectedDocument", Boolean::class.javaPrimitiveType, android.net.Uri::class.java)
            callback.isAccessible = true
            callback.invoke(activity, export, android.net.Uri.parse("content://studio.eyrax.android.test.fault/unavailable"))
        }
    }
    private fun systemBack() {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        // UiAutomation also synchronizes window/input transactions after key-up.
        val downTime = android.os.SystemClock.uptimeMillis()
        for (action in intArrayOf(android.view.KeyEvent.ACTION_DOWN, android.view.KeyEvent.ACTION_UP)) {
            val event = android.view.KeyEvent(downTime, android.os.SystemClock.uptimeMillis(), action, android.view.KeyEvent.KEYCODE_BACK, 0)
            event.source = android.view.InputDevice.SOURCE_KEYBOARD
            assertTrue("The system must receive the real Back event", instrumentation.uiAutomation.injectInputEvent(event, true))
        }
        instrumentation.waitForIdleSync()
    }

    private fun cancelDocumentPicker() {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val target = instrumentation.targetContext.packageName
        repeat(4) {
            val root = instrumentation.uiAutomation.rootInActiveWindow
            if (root?.packageName?.toString() == target) return
            check(root?.packageName?.toString()?.contains("documentsui") == true) { "Expected the isolated system document picker before cancelling" }
            systemBack()
            val until = android.os.SystemClock.uptimeMillis() + 1000
            while (android.os.SystemClock.uptimeMillis() < until) {
                if (instrumentation.uiAutomation.rootInActiveWindow?.packageName?.toString() == target) return
                android.os.SystemClock.sleep(50)
            }
        }
        throw AssertionError("The system document picker did not return to the vault after cancellation")
    }
    private fun systemNodes(node: AccessibilityNodeInfo): Sequence<AccessibilityNodeInfo> = sequence {
        yield(node)
        for (index in 0 until node.childCount) node.getChild(index)?.let { yieldAll(systemNodes(it)) }
    }

    private fun documentNode(predicate: (AccessibilityNodeInfo) -> Boolean): AccessibilityNodeInfo {
        val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
        val deadline = android.os.SystemClock.uptimeMillis() + 15000
        while (android.os.SystemClock.uptimeMillis() < deadline) {
            val root = automation.rootInActiveWindow
            if (root != null && root.packageName.toString().contains("documentsui")) {
                systemNodes(root).firstOrNull(predicate)?.let { return it }
            }
            android.os.SystemClock.sleep(100)
        }
        throw AssertionError("Expected control in the isolated system document picker was not available")
    }

    private fun documentClick(label: String) {
        val matched = documentNode { it.text?.toString()?.equals(label, true) == true || it.contentDescription?.toString()?.equals(label, true) == true }
        var node = matched
        while (!node.isClickable && node.parent != null) node = node.parent
        if (node.isClickable) {
            assertTrue("System document action must be clickable", node.performAction(AccessibilityNodeInfo.ACTION_CLICK))
            return
        }
        // Android 8 DocumentsUI handles file-row touches without publishing ACTION_CLICK.
        check(matched.packageName?.toString()?.contains("documentsui") == true && matched.isVisibleToUser && matched.isEnabled)
        val bounds = android.graphics.Rect().also { matched.getBoundsInScreen(it) }
        check(!bounds.isEmpty && bounds.left >= 0 && bounds.top >= 0)
        val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
        val downTime = android.os.SystemClock.uptimeMillis()
        for (action in intArrayOf(android.view.MotionEvent.ACTION_DOWN, android.view.MotionEvent.ACTION_UP)) {
            val event = android.view.MotionEvent.obtain(downTime, android.os.SystemClock.uptimeMillis(), action, bounds.exactCenterX(), bounds.exactCenterY(), 0)
            event.source = android.view.InputDevice.SOURCE_TOUCHSCREEN
            try { assertTrue("System document row must receive a real touch", automation.injectInputEvent(event, true)) }
            finally { event.recycle() }
        }
    }

    private fun documentName(name: String) {
        val node = documentNode { it.isEditable }
        val arguments = android.os.Bundle().apply { putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, name) }
        assertTrue(node.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, arguments))
    }
    private fun field(label: String) = onView(withTagValue(`is`(label as Any)))
    private fun scrollControl() = object : ViewAction {
            override fun getConstraints(): Matcher<View> = isEnabled()
            override fun getDescription() = "scroll to the vault control"
            override fun perform(ui: UiController, view: View) {
                val deadline = android.os.SystemClock.uptimeMillis() + 5000
                while ((!view.isLaidOut || view.isLayoutRequested) && android.os.SystemClock.uptimeMillis() < deadline) ui.loopMainThreadForAtLeast(50)
                if (!isDisplayingAtLeast(90).matches(view)) {
                    try { scrollTo().perform(ui, view) }
                    catch (failure: RuntimeException) {
                        val rect = android.graphics.Rect(); view.getGlobalVisibleRect(rect)
                        var parent = view.parent
                        while (parent is View && parent !is android.widget.ScrollView) parent = parent.parent
                        val scroll = parent as? android.widget.ScrollView
                        throw AssertionError("Control geometry: w=${view.width}, h=${view.height}, visible=$rect, scrollY=${scroll?.scrollY}, viewport=${scroll?.height}, child=${scroll?.getChildAt(0)?.height}, focus=${view.rootView.findFocus()?.javaClass?.simpleName}", failure)
                    }
                }
            }
    }
    private fun enter(label: String, value: String) {
        field(label).perform(scrollControl(), replaceText(value))
        onView(isRoot()).perform(object : ViewAction {
            override fun getConstraints(): Matcher<View> = isRoot()
            override fun getDescription() = "hide keyboard and wait for its actual visibility, not a stale IME callback"
            override fun perform(ui: UiController, view: View) {
                val manager = view.context.getSystemService(android.content.Context.INPUT_METHOD_SERVICE) as android.view.inputmethod.InputMethodManager
                manager.hideSoftInputFromWindow(view.windowToken, 0)
                val deadline = android.os.SystemClock.uptimeMillis() + 5000
                do {
                    ui.loopMainThreadForAtLeast(50)
                    val insets = androidx.core.view.ViewCompat.getRootWindowInsets(view)
                    if (insets != null && !insets.isVisible(androidx.core.view.WindowInsetsCompat.Type.ime())) return
                } while (android.os.SystemClock.uptimeMillis() < deadline)
                throw AssertionError("The keyboard remained visible after requesting dismissal")
            }
        })
    }
    private fun click(text: String) { onView(withText(text)).perform(scrollControl(), click()) }
    private fun descendants(view: View): Sequence<View> = sequence {
        yield(view)
        if (view is ViewGroup) for (index in 0 until view.childCount) yieldAll(descendants(view.getChildAt(index)))
    }
    private fun waitFor(text: String) {
        onView(isRoot()).perform(object : ViewAction {
            override fun getConstraints(): Matcher<View> = isRoot()
            override fun getDescription() = "wait for the synthetic vault screen"
            override fun perform(ui: UiController, view: View) {
                val deadline = System.currentTimeMillis() + 20000
                while (System.currentTimeMillis() < deadline) {
                    if (descendants(view).any { it is TextView && it.isLaidOut && it.width > 0 && it.height > 0 && it.isShown && it.isEnabled && it.text.toString().contains(text) }) return
                    ui.loopMainThreadForAtLeast(50)
                }
                val labels = descendants(view).filterIsInstance<TextView>().filter { it !is EditText }.map { it.text.toString() }.take(12).toList()
                throw AssertionError("Expected synthetic screen '$text'; non-input labels: $labels")
            }
        })
    }
    private fun assertUriReviewDiscarded(scenario: ActivityScenario<MainActivity>, master: String) {
        val focusDeadline = android.os.SystemClock.uptimeMillis() + 10000
        var focused = false
        while (!focused && android.os.SystemClock.uptimeMillis() < focusDeadline) {
            scenario.onActivity { focused = it.hasWindowFocus() }
            if (!focused) android.os.SystemClock.sleep(100)
        }
        if (!focused) {
            val dump = InstrumentationRegistry.getInstrumentation().uiAutomation.executeShellCommand("dumpsys window windows")
            val windows = android.os.ParcelFileDescriptor.AutoCloseInputStream(dump).use { it.readBytes().decodeToString() }
            InstrumentationRegistry.getInstrumentation().targetContext.cacheDir.resolve("focus-dump.txt").writeText(windows)
            fail("Recreated activity never regained window focus: " + windows.lines().filter { "mCurrentFocus" in it || "mFocusedApp" in it || "Window #" in it }.joinToString(" | "))
        }
        waitFor("Reanudar sesión")
        onView(withText("Revisar TOTP")).check(doesNotExist())
        scenario.onActivity { activity ->
            val leaked = descendants(activity.window.decorView).filterIsInstance<TextView>().any { it.text.contains("GEZDGNBVGY3TQOJQ") || it.text.contains("otpauth") }
            assertFalse("The URI secret must not reappear in restored state", leaked)
        }
        enter("Frase maestra", master)
        click("Reanudar sesión")
        waitFor("Importar TOTP desde URI")
        onView(withText("Consultar código TOTP")).check(doesNotExist())
    }
    private fun assertSecret(label: String, expected: String) {
        field(label).check { view, missing ->
            if (missing != null) throw missing
            val input = view as EditText
            assertTrue("Secret must be masked by default", input.transformationMethod != null)
            assertTrue("Secret must not enter saved view state", !input.isSaveEnabled)
            val attributes = input.rootView.layoutParams as WindowManager.LayoutParams
            assertTrue("Secret dialog must prohibit screen capture", attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
            assertTrue("Synthetic credential must match", input.text.toString() == expected)
        }
    }

    @Test
    fun localVaultApprovalSavingAndBackgroundRecovery() {
        assertTrue("Run only on a test emulator", Build.HARDWARE == "ranchu" || Build.HARDWARE == "goldfish")
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val permissions = context.packageManager.getPackageInfo(context.packageName, PackageManager.GET_PERMISSIONS).requestedPermissions.orEmpty()
        assertFalse(permissions.contains("android.permission.INTERNET"))
        assertEquals(0, context.applicationInfo.flags and ApplicationInfo.FLAG_ALLOW_BACKUP)
        val master = "frase-ficticia-larga-android"
        val restoredMaster = "nueva-frase-ficticia-restaurada"
        var accepted = ""
        val original = "ficticia-inicial-123"
        val stamp = System.nanoTime().toString()
        val saved = "confirmada-$stamp.eyrax"
        val bounded = ByteArray(1_048_576) { 42 }
        assertArrayEquals(bounded, EncryptedDocuments.readBounded(java.io.ByteArrayInputStream(bounded)))
        try {
            EncryptedDocuments.readBounded(java.io.ByteArrayInputStream(ByteArray(1_048_577)))
            fail("Oversized document must be rejected")
        } catch (_: IllegalArgumentException) { }
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            waitFor("Crear bóveda vacía")
            scenario.onActivity { activity -> assertTrue(activity.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0) }
            val rejected = "frase-corta-$stamp.eyrax"
            enter("Nombre de archivo", rejected)
            enter("Frase maestra", "corta")
            enter("Repite la frase solo para crear", "corta")
            click("Crear bóveda vacía")
            field("Frase maestra").check { view, missing ->
                if (missing != null) throw missing
                val input = view as EditText
                assertEquals(context.getString(R.string.master_too_short), input.error.toString())
                assertTrue(input.hasFocus())
            }
            assertFalse(context.noBackupFilesDir.resolve(rejected).exists())
            enter("Nombre de archivo", "../fuera.eyrax")
            enter("Frase maestra", master)
            enter("Repite la frase solo para crear", master)
            click("Crear bóveda vacía")
            waitFor("Usa un nombre simple")
            enter("Nombre de archivo", "inicial-$stamp.eyrax")
            enter("Frase maestra", master)
            enter("Repite la frase solo para crear", master)
            click("Crear bóveda vacía")
            waitFor("Añadir entrada")
            click("Añadir entrada")
            enter("Título", "Cuenta de prueba")
            enter("Usuario", "ficticio")
            enter("Sitio HTTPS", "https://example.invalid")
            enter("Contraseña ficticia", original)
            click("Añadir")
            waitFor("Consultar contraseña")
            click("Consultar contraseña")
            assertSecret("Contraseña", original)
            click("Cerrar")
            click("Editar datos de la cuenta")
            enter("Título", "Cuenta organizada")
            enter("Usuario", "usuario-editado")
            enter("Sitio HTTPS", "https://editada.invalid")
            click("Aplicar datos")
            waitFor("Cuenta organizada")
            click("Mover a un grupo")
            enter("Categoría", "Trabajo")
            enter("Grupo", "Equipo")
            enter("Subgrupo", "Administración")
            click("Aplicar ubicación")
            waitFor("Trabajo › Equipo › Administración")
            click("Consultar contraseña")
            assertSecret("Contraseña", original)
            click("Cerrar")
            click("Añadir entrada")
            enter("Título", "Cuenta secundaria")
            enter("Usuario", "otro")
            enter("Sitio HTTPS", "https://otra.invalid")
            enter("Contraseña ficticia", "otra-contraseña-ficticia")
            click("Añadir")
            waitFor("2 de 2 entradas")
            click("Cuenta secundaria\notro")
            click("Mover a un grupo")
            enter("Categoría", "Personal")
            enter("Grupo", "Equipo")
            enter("Subgrupo", "General")
            click("Aplicar ubicación")
            waitFor("Personal › Equipo › General")
            click("Categoría: Trabajo")
            waitFor("Grupo: Equipo")
            click("Grupo: Equipo")
            waitFor("Subgrupo: Administración")
            click("Subgrupo: Administración")
            waitFor("1 de 2 entradas")
            onView(withSubstring("Cuenta secundaria")).check(doesNotExist())
            systemBack()
            waitFor("Todas las entradas › Trabajo › Equipo")
            waitFor("Subgrupo: Administración")
            click("Consultar contraseña")
            assertSecret("Contraseña", original)
            systemBack()
            waitFor("Todas las entradas › Trabajo › Equipo")
            onView(withText("Consulta privada")).check(doesNotExist())
            systemBack()
            waitFor("Todas las entradas › Trabajo")
            waitFor("Grupo: Equipo")
            systemBack()
            waitFor("2 de 2 entradas")
            onView(withText("Subir un nivel")).check(doesNotExist())
            enter("Buscar cuentas", original)
            click("Buscar")
            waitFor("No hay cuentas que coincidan.")
            onView(withText("Consultar contraseña")).check(doesNotExist())
            click("Ver todas las entradas")
            waitFor("2 de 2 entradas")
            enter("Buscar cuentas", "ORGANIZADA")
            click("Buscar")
            waitFor("1 de 2 entradas")
            click("Categoría: Trabajo")
            click("Grupo: Equipo")
            scenario.moveToState(Lifecycle.State.CREATED)
            scenario.moveToState(Lifecycle.State.RESUMED)
            waitFor("Reanudar sesión")
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("2 de 2 entradas")
            field("Buscar cuentas").check { view, _ -> assertTrue((view as EditText).text.isEmpty()) }
            onView(withText("Subir un nivel")).check(doesNotExist())
            fun propose() {
                click("Proponer contraseña")
                enter("Referencia 1", "Bosque")
                enter("Referencia 2", "Luna")
                enter("Referencia 3", "Rio")
                click("Generar propuesta")
                waitFor("Confirmación manual")
                onView(withText("Confirmar cambio")).check(matches(not(isEnabled())))
            }
            propose()
            click("Descartar")
            waitFor("Consultar contraseña")
            click("Consultar contraseña")
            assertSecret("Contraseña", original)
            click("Cerrar")
            propose()
            field("Propuesta pendiente").check { view, _ -> accepted = (view as EditText).text.toString() }
            assertEquals(28, accepted.length)
            assertSecret("Propuesta pendiente", accepted)
            click("Ya cambié esta contraseña en el sitio y confirmo guardarla.")
            systemBack()
            waitFor("Revisar propuesta pendiente")
            click("Consultar contraseña vigente")
            assertSecret("Contraseña", original)
            systemBack()
            waitFor("Revisar propuesta pendiente")
            click("Revisar propuesta pendiente")
            waitFor("Confirmación manual")
            assertSecret("Propuesta pendiente", accepted)
            onView(withText("Confirmar cambio")).check(matches(not(isEnabled())))
            click("Mantener pendiente")
            waitFor("Revisar propuesta pendiente")
            click("Revisar propuesta pendiente")
            waitFor("Confirmación manual")
            assertSecret("Propuesta pendiente", accepted)
            click("Ya cambié esta contraseña en el sitio y confirmo guardarla.")
            var runningTaskId = -1
            scenario.onActivity { runningTaskId = it.taskId }
            val taskManager = context.getSystemService(android.content.Context.ACTIVITY_SERVICE) as android.app.ActivityManager
            val originalTask = taskManager.appTasks.single { taskIdentity(it) == runningTaskId }
            val home = InstrumentationRegistry.getInstrumentation().uiAutomation.executeShellCommand("input keyevent KEYCODE_HOME")
            android.os.ParcelFileDescriptor.AutoCloseInputStream(home).use { it.readBytes() }
            val backgroundDeadline = android.os.SystemClock.uptimeMillis() + 10000
            while (scenario.state != Lifecycle.State.CREATED && android.os.SystemClock.uptimeMillis() < backgroundDeadline) android.os.SystemClock.sleep(50)
            assertEquals("The real launcher must put the vault in the background", Lifecycle.State.CREATED, scenario.state)
            InstrumentationRegistry.getInstrumentation().waitForIdleSync()
            originalTask.moveToFront()
            val foregroundDeadline = android.os.SystemClock.uptimeMillis() + 10000
            while (scenario.state != Lifecycle.State.RESUMED && android.os.SystemClock.uptimeMillis() < foregroundDeadline) android.os.SystemClock.sleep(50)
            assertEquals("Returning to the existing task must resume the tracked activity", Lifecycle.State.RESUMED, scenario.state)
            waitFor("Reanudar sesión")
            enter("Frase maestra", "incorrecta-ficticia")
            click("Reanudar sesión")
            waitFor("Reanudar sesión")
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Revisar propuesta pendiente")
            click("Consultar contraseña vigente")
            assertSecret("Contraseña", original)
            click("Cerrar")
            click("Revisar propuesta pendiente")
            waitFor("Confirmación manual")
            assertSecret("Propuesta pendiente", accepted)
            onView(withText("Confirmar cambio")).check(matches(not(isEnabled())))
            click("Ya cambié esta contraseña en el sitio y confirmo guardarla.")
            click("Confirmar cambio")
            waitFor("Guardar copia nueva")
            click("Guardar copia nueva")
            enter("Nombre de la nueva copia", saved)
            click("Guardar")
            waitFor("Copia guardada")
            val bytes = context.noBackupFilesDir.resolve(saved).readBytes()
            assertTrue(bytes.copyOfRange(0, 7).contentEquals("EYRAX01".toByteArray()))
            assertFalse(bytes.toString(Charsets.ISO_8859_1).contains(accepted))
            scenario.moveToState(Lifecycle.State.CREATED)
            scenario.moveToState(Lifecycle.State.RESUMED)
            waitFor("Reanudar sesión")
            enter("Frase maestra", "incorrecta-ficticia")
            click("Reanudar sesión")
            waitFor("Reanudar sesión")
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Consultar contraseña")
            click("Consultar contraseña")
            assertSecret("Contraseña", accepted)
            click("Cerrar")
            scenario.recreate()
            waitFor("Reanudar sesión")
            field("Frase maestra").check { view, _ -> assertTrue((view as EditText).text.isEmpty()) }
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Bloquear")
            click("Bloquear")
            waitFor("Abrir bóveda")
            enter("Frase maestra", master)
            click("Abrir bóveda")
            waitFor("Consultar contraseña")
            click("Consultar contraseña")
            assertSecret("Contraseña", accepted)
            click("Cerrar")
            click("Bloquear")
            waitFor("Abrir bóveda")
            enter("Frase maestra", master)
            click("Abrir bóveda")
            waitFor("Exportar respaldo cifrado")
            click("Enviar a papelera")
            waitFor("Retirar cuenta")
            click("Cancelar")
            waitFor("Papelera (0)")
            click("Consultar contraseña")
            assertSecret("Contraseña", accepted)
            click("Cerrar")
            click("Enviar a papelera")
            click("Enviar a papelera")
            waitFor("Papelera (1)")
            onView(withSubstring("Cuenta organizada")).check(doesNotExist())
            click("Guardar copia nueva")
            enter("Nombre de la nueva copia", "papelera-$stamp.eyrax")
            click("Guardar")
            waitFor("Copia guardada")
            click("Bloquear")
            waitFor("Abrir bóveda")
            enter("Frase maestra", master)
            click("Abrir bóveda")
            waitFor("Papelera (1)")
            click("Papelera (1)")
            waitFor("Papelera · 1")
            waitFor("usuario-editado")
            onView(withText("Consultar contraseña")).check(doesNotExist())
            systemBack()
            waitFor("Papelera (1)")
            click("Papelera (1)")
            click("Restaurar entrada")
            waitFor("Entrada restaurada.")
            waitFor("Trabajo › Equipo › Administración")
            click("Consultar contraseña")
            assertSecret("Contraseña", accepted)
            click("Cerrar")
            click("Guardar copia nueva")
            enter("Nombre de la nueva copia", "recuperada-$stamp.eyrax")
            click("Guardar")
            waitFor("Copia guardada")
            click("Cuenta secundaria\notro")
            click("Enviar a papelera")
            click("Enviar a papelera")
            waitFor("Papelera (1)")
            click("Papelera (1)")
            click("Eliminar de esta copia")
            onView(withText("Eliminar entrada")).check(matches(not(isEnabled())))
            click("Entiendo que esta copia dejará de permitir restaurar la entrada.")
            systemBack()
            waitFor("Papelera · 1")
            click("Eliminar de esta copia")
            onView(withText("Eliminar entrada")).check(matches(not(isEnabled())))
            click("Entiendo que esta copia dejará de permitir restaurar la entrada.")
            click("Eliminar entrada")
            waitFor("La papelera está vacía.")
            click("Volver a cuentas")
            waitFor("Papelera (0)")
            click("Guardar copia nueva")
            enter("Nombre de la nueva copia", "sin-papelera-$stamp.eyrax")
            click("Guardar")
            waitFor("Copia guardada")
            val beforeProviderFailure = context.noBackupFilesDir.listFiles()!!.associate { it.name to it.readBytes().toList() }
            unavailableDocument(scenario, true)
            waitFor("Documento seleccionado.")
            click("Exportar respaldo cifrado")
            enter("Frase de recuperación", "recuperacion-ficticia-independiente")
            enter("Repite la frase de recuperación", "recuperacion-ficticia-independiente")
            click("Cifrar y exportar")
            waitFor("No se pudo completar la operación.")
            waitFor("Reanudar sesión")
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Descartar destino del respaldo")
            assertEquals(beforeProviderFailure, context.noBackupFilesDir.listFiles()!!.associate { it.name to it.readBytes().toList() })
            click("Descartar destino del respaldo")
            waitFor("Selección descartada.")
            onView(withText("Cambiar destino del respaldo")).check(doesNotExist())
            unavailableDocument(scenario, true)
            waitFor("Cambiar destino del respaldo")
            click("Cambiar destino del respaldo")
            documentNode { it.isEditable }
            cancelDocumentPicker()
            waitFor("Reanudar sesión")
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Selección cancelada o no válida.")
            onView(withText("Cambiar destino del respaldo")).check(doesNotExist())
            assertEquals(beforeProviderFailure, context.noBackupFilesDir.listFiles()!!.associate { it.name to it.readBytes().toList() })
            unavailableDocument(scenario, true)
            waitFor("Cambiar destino del respaldo")
            click("Cambiar destino del respaldo")
            val externalName = "EYRAX-prueba-$stamp.eyrax"
            documentName(externalName)
            documentClick("Save")
            waitFor("Reanudar sesión")
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Exportar respaldo cifrado")
            click("Exportar respaldo cifrado")
            val recovery = "recuperacion-ficticia-independiente"
            enter("Frase de recuperación", recovery)
            enter("Repite la frase de recuperación", "distinta")
            click("Cifrar y exportar")
            waitFor("Las frases no coinciden.")
            enter("Repite la frase de recuperación", recovery)
            click("Cifrar y exportar")
            waitFor("Respaldo cifrado escrito y verificado.")
            enter("Frase maestra", master)
            click("Reanudar sesión")
            waitFor("Bloquear")
            click("Bloquear")
            waitFor("Seleccionar respaldo cifrado")
            unavailableDocument(scenario, false)
            waitFor("Leer respaldo seleccionado")
            click("Leer respaldo seleccionado")
            waitFor("No se pudo completar la operación.")
            assertEquals(beforeProviderFailure, context.noBackupFilesDir.listFiles()!!.associate { it.name to it.readBytes().toList() })
            click("Descartar respaldo seleccionado")
            waitFor("Selección descartada.")
            onView(withText("Leer respaldo seleccionado")).check(doesNotExist())
            unavailableDocument(scenario, false)
            waitFor("Cambiar respaldo seleccionado")
            click("Cambiar respaldo seleccionado")
            documentClick(externalName)
            waitFor("Leer respaldo seleccionado")
            click("Leer respaldo seleccionado")
            waitFor("Autenticar y restaurar")
            val restoredName = "restaurada-$stamp.eyrax"
            enter("Nombre de la copia restaurada", restoredName)
            enter("Frase de recuperación", "recuperacion-incorrecta-ficticia")
            enter("Nueva frase maestra", restoredMaster)
            enter("Repite la nueva frase maestra", restoredMaster)
            click("Autenticar y restaurar")
            waitFor("Leer respaldo seleccionado")
            assertFalse(context.noBackupFilesDir.resolve(restoredName).exists())
            click("Leer respaldo seleccionado")
            waitFor("Autenticar y restaurar")
            enter("Nombre de la copia restaurada", restoredName)
            enter("Frase de recuperación", recovery)
            enter("Nueva frase maestra", restoredMaster)
            enter("Repite la nueva frase maestra", restoredMaster)
            click("Autenticar y restaurar")
            waitFor("Respaldo autenticado y restaurado en una copia nueva.")
            waitFor("Trabajo › Equipo › Administración")
            click("Consultar contraseña")
            assertSecret("Contraseña", accepted)
            click("Cerrar")
            assertArrayEquals(bytes, context.noBackupFilesDir.resolve(saved).readBytes())
            click("Bloquear")
            waitFor("Abrir bóveda")
            enter("Frase maestra", restoredMaster)
            click("Abrir bóveda")
            waitFor("Consultar contraseña")
            click("Consultar contraseña")
            assertSecret("Contraseña", accepted)
            click("Cerrar")
            androidx.test.espresso.Espresso.closeSoftKeyboard()
            systemBack()
            val rootBackgroundDeadline = android.os.SystemClock.uptimeMillis() + 10000
            while (scenario.state == Lifecycle.State.RESUMED && android.os.SystemClock.uptimeMillis() < rootBackgroundDeadline) android.os.SystemClock.sleep(50)
            assertTrue("Root Back must retain the platform exit behavior", scenario.state != Lifecycle.State.RESUMED)
        }
        ActivityScenario.launch(MainActivity::class.java).use {
            waitFor("Reanudar sesión")
            enter("Frase maestra", restoredMaster)
            click("Reanudar sesión")
            waitFor("Consultar contraseña")
            click("Consultar contraseña")
            assertSecret("Contraseña", accepted)
            click("Cerrar")
            click("Bloquear")
            waitFor("Abrir bóveda")
        }
    }
}

