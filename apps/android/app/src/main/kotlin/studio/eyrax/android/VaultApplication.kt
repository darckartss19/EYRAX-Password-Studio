package studio.eyrax.android

import android.app.Application
import studio.eyrax.core.MobileVault
import java.util.concurrent.Executors

/** The process owns the native session; all access uses the same worker. */
class VaultApplication : Application() {
    val worker = Executors.newSingleThreadExecutor()
    val vault by lazy { MobileVault(noBackupFilesDir.absolutePath) }
    var currentName = "boveda.eyrax"
    private var protectionFailed = false

    fun protect() {
        try {
            if (vault.isOpen()) vault.suspend()
            protectionFailed = false
        } catch (failure: Exception) {
            protectionFailed = true
            throw failure
        }
    }

    fun completeProtection() {
        if (protectionFailed) protect()
    }
}
