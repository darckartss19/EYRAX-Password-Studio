# Contrato de recuperación móvil

## Motor Rust / Kotlin

`MobileVault.export_backup(recovery)` devuelve bytes del formato normal EYRAX01, con nueva clave, salt e identificador y protegidos por la frase de recuperación. Incluye el estado vigente de la bóveda, incluso cambios sin guardar. No cambia revisión ni indicador dirty. Requiere sesión abierta y ninguna propuesta pendiente; no exporta una propuesta no confirmada. El motor autentica el resultado en memoria antes de devolverlo.

`MobileVault.restore_backup(bytes, name, recovery, master)` exige sesión cerrada, incluso sin una sesión suspendida. Autentica y valida el paquete antes de crear un archivo privado nuevo. El archivo usa nuevas claves y la frase maestra suministrada; se verifica antes de adoptar la sesión. Se rechazan rutas, nombres ocultos, enlaces simbólicos, archivos existentes, frases inválidas, contenido alterado, formato incorrecto y paquetes mayores de 1 MiB. Un error no adopta el contenido ni reemplaza una sesión abierta.

Las frases cruzan el puente como buffers temporales, no como parte del resultado o metadatos. Rust usa Zeroizing; Kotlin limpia sus ByteArray al terminar. No se garantiza borrado físico de todas las copias gestionadas por Android/JNA/IME. No se aceptan credenciales reales en esta beta.

## Proveedor de documentos Android

El acceso externo usa ACTION_CREATE_DOCUMENT o ACTION_OPEN_DOCUMENT y una URI `content:` seleccionada por el usuario. No se transforma la URI en una ruta ni se piden permisos generales de almacenamiento. No se retienen permisos persistentes; tras perder la actividad/proceso puede ser necesario volver a seleccionar el documento.

La selección de destino se realiza antes de pedir la frase de recuperación. Si existía una sesión, la pausa del selector la protege y exige autenticación al volver. Después de cifrar el respaldo se limpia la frase y se suspende la sesión **antes de llamar al proveedor externo**. Solo el ciphertext entra en sus streams. La escritura se considera verificada cuando una lectura nueva y acotada coincide exactamente con los bytes autenticados por Rust.

La restauración lee primero el documento, con límite de 1 MiB y un byte de detección de exceso, y solo después pide las frases. Los buffers que atraviesan ese paso contienen ciphertext. El destino interno es un archivo nuevo en noBackupFilesDir.

Un proveedor puede fallar, bloquearse, revocar acceso o dejar un documento parcial. No se informa éxito hasta completar la comprobación. La aplicación no elimina automáticamente el documento externo ante fallo y la bóveda original se conserva. Leer de vuelta no demuestra persistencia duradera en una nube o USB. Esas condiciones requieren pruebas operativas adicionales.

Referencia consultada: [Storage Access Framework — Android Developers](https://developer.android.com/training/data-storage/shared/documents-files). ACTION_CREATE_DOCUMENT crea un documento nuevo; el selector estándar añade un sufijo si el nombre ya existe.
