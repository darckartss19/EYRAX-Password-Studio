# Android 0.1.2 local — respaldo y recuperación cifrados

Entregable: `outputs/EYRAX-Android-local-v0.1.2-debug.apk`, fuera del repositorio EYRAX.

SHA256: `C7C2F663E940FDB059E7E39B0E87C733F2A3F909427A29679915D593B952C6E6`.

Aplicación `studio.eyrax.android`, versión `0.1.2-local`, código 3; firma de desarrollo, Android 8 o posterior, ARM64 y x86_64. Solo datos ficticios. La beta continúa incompleta.

## Funciones incorporadas

- Exportación explícita de la bóveda vigente, incluidos cambios sin guardar, con frase de recuperación y claves nuevas. Las propuestas pendientes deben resolverse primero. Exportar no marca como guardada la copia interna.
- Selección de documento nuevo mediante el selector del sistema, sin permisos de Internet ni almacenamiento general. La sesión se protege durante la selección y también antes de transferir ciphertext al proveedor.
- Lectura de comprobación después de escribir. Solo se muestra éxito si coincide exactamente con el paquete autenticado por Rust. La frase temporal se limpia antes de llamar al proveedor externo.
- Restauración desde un documento seleccionado: lectura acotada antes de pedir las frases, autenticación de contenido y creación de una copia privada nueva con una frase maestra nueva. No sobrescribe archivos existentes ni reemplaza una sesión abierta o protegida.
- Se mantienen el generador con tres referencias, revisión manual y recuperación de propuestas entre aplicaciones de 0.1.1.

El [contrato de recuperación móvil](../contracts/mobile-recovery.md) explica los límites de confianza y el tratamiento de fallos. La implementación reutiliza Argon2id y XChaCha20-Poly1305 del motor existente; no incorpora dependencias criptográficas nuevas ni afirma una auditoría externa.

## Pruebas y resultados

Los registros citados se encuentran en work, en la carpeta de trabajo exterior al repositorio.

| Comprobación | Resultado | Evidencia |
| --- | --- | --- |
| Rust móvil: sesión, propuestas y recuperación | 6 aprobadas, sin omisiones | `mobile-backup-green.log` |
| Sesión de escritorio usada por el puente móvil | 13 aprobadas, sin omisiones | `mobile-backup-session-regression.log` |
| Kotlin/JVM contra la biblioteca Rust real | 3 aprobadas, sin errores ni omisiones | `android-backup-kotlin-results.xml` |
| Recorrido gráfico en Android 16 AOSP x86_64 | 1 aprobada, 42,008 segundos | `android-backup-flow-final.log` |
| Android Lint final | No issues found | `android-backup-lint-results.txt` |
| Clippy de motor, sesión y móvil, todos los targets y advertencias como errores | Aprobado | `mobile-backup-clippy.log` |
| Firma debug, alineación ZIP de 16 KB y permisos | Aprobado; ningún permiso solicitado | `android-backup-signature.log`, `android-backup-alignment.log`, `android-backup-permissions.log` |
| Cuatro bibliotecas ELF dentro del APK final | Segmentos LOAD alineados al menos a 16 KB | `android-backup-native-review.json` |

Las dos pruebas Rust nuevas de recuperación usan carpetas independientes para simular origen y destino. Verifican frase incorrecta, alteración del paquete, formato inválido, exceso de 1 MiB, frase maestra nueva demasiado corta, rutas inválidas, sesión activa, archivos existentes, cifrado del secreto, rechazo de propuestas sin resolver y reapertura con la nueva frase. Una simulación entre carpetas no acredita dos teléfonos físicos.

La prueba instrumentada conserva los recorridos anteriores de propuestas y protección. Después abre el **selector real de Android**, crea un documento de respaldo con nombre ficticio único, reanuda la sesión y comprueba la repetición de la frase de recuperación antes de exportar. Verifica el mensaje de escritura comprobada, vuelve a bloquear y selecciona el documento real para restaurarlo. Una frase de recuperación incorrecta no crea archivo. Con la correcta restaura en una copia nueva y comprueba el secreto, la reapertura con la frase maestra nueva y que la copia interna anterior conserva exactamente sus bytes.

También comprueba en Android una lectura del tamaño máximo de 1 MiB y el rechazo de 1 MiB más un byte. Las ventanas de consulta siguen probándose con FLAG_SECURE y los campos secretos sin estado guardado. No se generaron capturas de secretos.

El primer candidato pasó el mismo recorrido en 42,633 segundos (`android-backup-flow.log`). Lint detectó una advertencia de localización en el mensaje de selector ausente; se movió a recursos y se reconstruyó. El candidato final, con el hash de esta entrega, pasó de nuevo. Construcciones: `android-backup-build.log` y `android-backup-build-final.log`. El intento inicial RED se conserva en `mobile-backup-red.log`; falló por las operaciones móviles aún ausentes.

## Revisión de interacción

| Antes | Después | Motivo |
| --- | --- | --- |
| Copias confinadas a la aplicación | Respaldo cifrado en documento elegido por el usuario | Permitir conservar una copia fuera de la aplicación |
| Sin recuperación Android | Autenticación y copia privada nueva con frase maestra nueva | Recuperar sin sobrescribir la bóveda existente |
| Frase y selector podrían coexistir | Elegir documento antes de pedir la frase | Evitar transportar secretos durante la selección |
| Entrada externa sin límite en la interfaz | Lectura acotada antes de pedir frases | Rechazar documentos excesivos con memoria acotada |
| Escritura externa sin comprobación | Comparación exacta después de cerrar y releer | No informar éxito ante copia incompleta o distinta |

## Reproducción y límites

`apps/android/build-local-apk-windows.ps1` genera enlaces Kotlin, ambas bibliotecas y los APK; ejecuta las tres pruebas JVM, Lint y verificaciones del paquete. Requiere WorkDirectory, JavaDirectory, AndroidSdk y Destination nuevo. `test-core-windows.ps1` ahora exige exactamente tres pruebas JVM sin omisiones. La clase instrumentada sigue siendo `studio.eyrax.android.LocalVaultFlowTest`; `test-emulator-windows.ps1` la ejecuta sobre una sesión propia verificada. En esta ejecución se usó ADB aislado 60603, serial emulator-5564, y se conservaron registros separados para ambos candidatos.

Se probó el proveedor local de documentos del emulador y dos ciclos completos con archivos distintos. **No se probaron USB ni teléfonos físicos, proveedores de nube, corte de energía o retirada de unidad durante la escritura.** Un proveedor puede dejar un documento vacío o parcial si se cancela o falla. La aplicación conserva la bóveda original y no elimina automáticamente ese documento externo. Releer una copia no prueba su durabilidad futura en otro medio.

El emulador propio, su QEMU y el servidor ADB 60603 quedaron detenidos y verificados: `android-backup-cleanup.json`. Mapa local actualizado sin servicios externos: 2132 nodos, 4505 relaciones y 130 comunidades; `graphify-android-backup.log` y `graphify-out/graph.html`.

Siguen pendientes organización y edición completas, auditoría, TOTP, sincronización, compartición, passkeys y autofill en Android; recuperación de una propuesta tras finalizar el proceso, pruebas API 26/ARM64 físicas, accesibilidad manual y revisión de seguridad externa. La firma es de desarrollo. Los resultados no autorizan usar credenciales reales.
