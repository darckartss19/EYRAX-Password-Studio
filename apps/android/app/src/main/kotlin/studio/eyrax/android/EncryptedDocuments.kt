package studio.eyrax.android

import android.content.ContentResolver
import android.net.Uri
import java.io.ByteArrayOutputStream
import java.io.InputStream

/** Document providers receive ciphertext only. Never resolve a URI into a file path. */
internal object EncryptedDocuments {
    private const val MAX_BYTES = 1_048_576

    fun read(resolver: ContentResolver, uri: Uri): ByteArray {
        require(uri.scheme == "content") { "Selecciona un documento con el selector del sistema." }
        return resolver.openInputStream(uri)?.use { readBounded(it) }
            ?: throw IllegalStateException("No se pudo abrir el respaldo seleccionado.")
    }

    internal fun readBounded(input: InputStream): ByteArray {
        val output = ByteArrayOutputStream()
        val buffer = ByteArray(8192)
        while (true) {
            val count = input.read(buffer, 0, minOf(buffer.size, MAX_BYTES + 1 - output.size()))
            if (count < 0) break
            if (count == 0) throw IllegalStateException("No se pudo completar la lectura del respaldo.")
            output.write(buffer, 0, count)
            require(output.size() <= MAX_BYTES) { "El respaldo supera el límite de 1 MiB." }
        }
        return output.toByteArray()
    }

    fun writeVerified(resolver: ContentResolver, uri: Uri, bytes: ByteArray) {
        require(uri.scheme == "content" && bytes.size in 1..MAX_BYTES)
        resolver.openOutputStream(uri, "wt")?.use { output ->
            output.write(bytes)
            output.flush()
        } ?: throw IllegalStateException("No se pudo escribir el respaldo seleccionado.")
        check(read(resolver, uri).contentEquals(bytes)) { "No se pudo verificar la copia escrita. Conserva tu bóveda y repite el respaldo." }
    }
}
