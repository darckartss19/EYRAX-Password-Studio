package studio.eyrax.android

import android.app.Activity
import android.app.AlertDialog
import android.app.Application
import android.os.Bundle
import android.os.SystemClock
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Diagnostic only, outside the graphical controller run: does ActivityScenario.recreate() lose window focus
 * when a generic platform dialog is dismissed during onPause? Separates the trigger from EYRAX dialog code.
 */
@RunWith(AndroidJUnit4::class)
class FocusProbeTest {
    private enum class Dialog { NONE, DISMISSED_ON_PAUSE, DISMISSED_BEFORE_RECREATE, DISMISSED_ON_DESTROY, CLOSED_BY_PLATFORM }

    private fun recreateRegainsFocus(mode: Dialog): Boolean {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val app = instrumentation.targetContext.applicationContext as VaultApplication
        app.worker.submit { app.vault.lock(true) }.get()
        val shown = mutableListOf<AlertDialog>()
        val dismissOnPause = object : Application.ActivityLifecycleCallbacks {
            override fun onActivityPaused(activity: Activity) { if (mode == Dialog.DISMISSED_ON_PAUSE) { shown.toList().forEach { it.dismiss() }; shown.clear() } }
            override fun onActivityCreated(activity: Activity, state: Bundle?) {}
            override fun onActivityStarted(activity: Activity) {}
            override fun onActivityResumed(activity: Activity) {}
            override fun onActivityStopped(activity: Activity) {}
            override fun onActivitySaveInstanceState(activity: Activity, state: Bundle) {}
            override fun onActivityDestroyed(activity: Activity) { if (mode == Dialog.DISMISSED_ON_DESTROY) { shown.toList().forEach { it.dismiss() }; shown.clear() } }
        }
        app.registerActivityLifecycleCallbacks(dismissOnPause)
        try {
            ActivityScenario.launch(MainActivity::class.java).use { scenario ->
                @Suppress("UNCHECKED_CAST") val generic = scenario as ActivityScenario<Activity>
                waitFocus(generic, false)
                if (mode != Dialog.NONE) {
                    // Generic platform dialog: no EYRAX dialog code and no FLAG_SECURE on the dialog window.
                    scenario.onActivity { activity ->
                        val box = AlertDialog.Builder(activity).setTitle("Sonda").setMessage("Diálogo ficticio").setPositiveButton("Aceptar", null).create()
                        box.show(); shown.add(box)
                    }
                    assertTrue("Probe dialog must take focus", waitFocus(generic, true))
                }
                if (mode == Dialog.DISMISSED_BEFORE_RECREATE) {
                    scenario.onActivity { shown.toList().forEach { it.dismiss() }; shown.clear() }
                    assertTrue("Activity must regain focus once the dialog is gone", waitFocus(generic, false))
                }
                scenario.recreate()
                return waitFocus(generic, false)
            }
        } finally {
            app.unregisterActivityLifecycleCallbacks(dismissOnPause)
        }
    }

    /** True once the activity window's focus differs from [dialogOnTop]: a dialog on top holds focus instead. */
    private fun waitFocus(scenario: ActivityScenario<Activity>, dialogOnTop: Boolean): Boolean {
        val deadline = SystemClock.uptimeMillis() + 10000
        while (SystemClock.uptimeMillis() < deadline) {
            InstrumentationRegistry.getInstrumentation().waitForIdleSync()
            var focused = false
            scenario.onActivity { focused = it.hasWindowFocus() }
            if (focused != dialogOnTop) return true
            SystemClock.sleep(100)
        }
        return false
    }

    @Test
    fun controlRecreateWithoutDialog() = assertTrue("Lost focus after recreate without dialog", recreateRegainsFocus(Dialog.NONE))

    @Test
    fun recreateWithGenericDialogDismissedOnPause() = assertTrue("Lost focus after recreate with a generic dialog dismissed during onPause", recreateRegainsFocus(Dialog.DISMISSED_ON_PAUSE))

    @Test
    fun recreateWithGenericDialogDismissedOnDestroy() = assertTrue("Lost focus after recreate with a generic dialog dismissed during onDestroy", recreateRegainsFocus(Dialog.DISMISSED_ON_DESTROY))

    @Test
    fun recreateWithGenericDialogLeftForPlatform() = assertTrue("Lost focus after recreate with a generic dialog left for the platform to close", recreateRegainsFocus(Dialog.CLOSED_BY_PLATFORM))

    @Test
    fun recreateAfterGenericDialogDismissedBeforehand() = assertTrue("Lost focus after recreate with a generic dialog dismissed beforehand", recreateRegainsFocus(Dialog.DISMISSED_BEFORE_RECREATE))
}
