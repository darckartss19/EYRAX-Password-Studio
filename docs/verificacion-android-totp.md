# Android: autenticador TOTP

## Implementación y contrato

Se reutiliza el motor TOTP existente, basado en [RFC 6238](https://www.rfc-editor.org/rfc/rfc6238). El puente móvil añade configuración con semilla Base32, algoritmo SHA1/SHA256/SHA512, 6/8 dígitos y periodos de 15/30/60 segundos. Configurar y retirar requieren confirmación explícita y rechazan una propuesta de contraseña pendiente. No se añade criptografía ni dependencia nueva.

La consulta `totpAt(id, timestamp)` devuelve los bytes del código, el instante solicitado y los segundos restantes. Es pasiva: no renueva la actividad ni evita que expire el desbloqueo. El botón de consulta sí registra la acción inicial del propietario. La semilla solo entra en el formulario de configuración y no forma parte del resumen ni se vuelve a mostrar al reemplazar el autenticador.

La configuración se guarda en el sobre cifrado existente. La retirada afecta a la copia actual, conserva la contraseña de la cuenta y no borra archivos anteriores ni desactiva el segundo factor en el servicio externo. Guardar o reemplazar la configuración tampoco activa el segundo factor del sitio.

## Interfaz y privacidad

| Antes | Después | Motivo |
| --- | --- | --- |
| Indicador TOTP sin controles Android | Configuración manual y retirada con confirmación | Gestionar el autenticador desde la cuenta |
| Sin código en la interfaz | Campo oculto, cuenta atrás y actualización automática | Consultar un código con su tiempo de validez |
| Sin contrato para resultados compuestos sensibles | Limpieza de bytes también para el registro de código TOTP | Cubrir éxito, fallo y respuesta tardía tras pausa |
| Sin validación temporal de la presentación | Código oculto al vencer o retroceder el reloj, seguido de nueva consulta | Evitar prolongar una ventana antigua |

Cambiar la semilla o cualquier parámetro desmarca la confirmación. El código es oculto por defecto, sin selección/copia, sin estado de vista guardado y en ventana protegida. La consulta se cierra y limpia al pausar; no reaparece automáticamente al reanudar. El temporizador se cancela al cerrar. Las actualizaciones nativas no cuentan como actividad del usuario.

La cuenta atrás comprueba el reloj del dispositivo y oculta el valor vencido antes de solicitar otro. No ofrece garantías de tiempo real si Android bloquea el hilo de interfaz. Los resultados descartados o fallidos también limpian sus bytes; esto no garantiza borrar todas las copias de cadenas de Android/JVM. Almacenar semilla y contraseña en la misma bóveda significa que una bóveda comprometida puede exponer ambas.

## Estado de verificación

Se conservan el RED por métodos móviles ausentes (`work/mobile-totp-red.log`) y los tres casos verdes iniciales (`work/mobile-totp-green.log`). Incluyen los vectores públicos de los tres algoritmos, códigos de 6/8 dígitos, periodos, guardado/restauración, retirada confirmada e intentos inválidos sin mutación.

Pasaron 38 pruebas Rust: 20 móviles, 13 de sesión y 5 del núcleo TOTP (`work/mobile-totp-regression.log`, `work/mobile-totp-shared.log`). Clippy con advertencias tratadas como errores y formato pasaron. Pasaron además 11 pruebas Kotlin: 7 contra Rust, 2 de navegación/búsqueda y 2 de cuenta atrás. Los cuatro recorridos gráficos pasaron: `OK (4 tests)`, 169,269 s y cuatro estados de caso 0 (`work/android-totp-final-flow.log`). El caso gráfico nuevo compara el código con una implementación independiente mediante HMAC de la plataforma, observa el cambio automático en un periodo de 15 segundos y prueba confirmaciones, privacidad, pausa y retirada.

Siguen pendientes QR/URI de aprovisionamiento, teléfono físico, sincronización de reloj con servicios externos, accesibilidad manual, otras funciones de la beta y revisión criptográfica externa. Solo semillas públicas y datos ficticios. La beta no está completa.


## Compilación y diagnóstico de las pruebas gráficas

La compilación inicial detectó un nombre de propiedad incorrecto para la altura mínima del selector Android (`work/android-totp-build.log`). Se corrigió a `minimumHeight`; la compilación completa pasó en `work/android-totp-build-final.log`, con Lint sin incidencias y sin nuevas dependencias. Candidato versión `0.1.10-local`, código 11, SHA-256 `41B28326F718CD684A98905AEE71F42B6BCDE77A8F45531366B690E7F3DD2E9F`.

El primer intento gráfico falló en la inyección de pulsaciones (`work/android-totp-flow-input-failure.log`); un caso aislado también falló (`work/android-totp-focused-flow.log`). Se inspeccionó el estado del emulador: entrada habilitada, sin congelación ni bloqueo de pantalla (`work/android-totp-input-state.log`). Se reinició únicamente el Android invitado propio y se verificó el cambio de identificador de arranque (`work/android-totp-boot-recheck.json`). No se atribuye una causa de controlador concreta a ese fallo.

Tras el reinicio, el caso aislado avanzó hasta el selector de dígitos; Espresso elegía la raíz de la actividad sin foco (`work/android-totp-focused-reboot-flow.log`). Se ajustó exclusivamente el localizador de la prueba para seleccionar la ventana con foco, manteniendo pulsaciones reales y el mismo APK principal. Compilación del APK de pruebas: `work/android-totp-test-selector-build.log`. El caso TOTP aislado pasó en 33,213 s (`work/android-totp-focused-selector-flow.log`). Después pasó la suite completa de cuatro casos con ese APK de pruebas y el mismo APK principal (`work/android-totp-final-flow.log`).


## Entrega y evidencia final

APK `outputs/EYRAX-Android-local-v0.1.10-debug.apk`, versión `0.1.10-local`, código 11. SHA-256: `41B28326F718CD684A98905AEE71F42B6BCDE77A8F45531366B690E7F3DD2E9F`. Se extrajo el APK instalado y se comprobó su coincidencia SHA-256 con el candidato antes de entregar esa misma copia. Guía `outputs/EYRAX-Android-local-v0.1.10-LEEME.txt`; resumen `work/android-totp-verification-summary.json`. Los APKs anteriores se conservan.

| Comprobación | Resultado | Evidencia en `work/` |
| --- | --- | --- |
| Rust móvil | 20 aprobadas, incluidas consulta pasiva y expiración simulada | `mobile-totp-regression.log` |
| Sesión y núcleo TOTP | 13 + 5 aprobadas | `mobile-totp-shared.log` |
| Formato y Clippy | PASS; advertencias tratadas como errores | `mobile-totp-clippy.log` |
| Kotlin con Rust real | 7 aprobadas | `android-totp-NativeVaultTest-results.xml` |
| Navegación y validez temporal | 2 + 2 aprobadas | `android-totp-EntryBrowserTest-results.xml`, `android-totp-TotpCountdownTest-results.xml` |
| Recorridos gráficos completos | 4 aprobados, 169,269 s | `android-totp-final-flow.log` |
| Compilación, Lint, firma y alineación | PASS; Lint sin incidencias | `android-totp-build-final.log`, `android-totp-test-selector-build.log`, `android-totp-lint-results.txt`, `android-totp-signature.log`, `android-totp-alignment.log` |
| Bibliotecas empaquetadas | Cuatro ELF, ambas arquitecturas y siete operaciones exportadas verificadas | `android-totp-native-review.json`, `android-totp-native-review.log` |
| Permisos y proveedor sintético | Sin Internet ni acceso general al almacenamiento; proveedor ausente del APK principal | `android-totp-permissions.log`, `android-totp-manifest.log` |

El verificador `work/verify-android-totp-apk.py` comprueba las máquinas ELF64 y alineación de 16 KiB, las copias combinadas contra la compilación Rust y el resultado de reproducir `llvm-strip --strip-unneeded` contra el APK empaquetado. Las operaciones comprobadas incluyen configurar, retirar y consultar TOTP, además de auditoría e historial. La compilación y sus exportaciones ARM64 no equivalen a ejecutarlas en un teléfono.

El caso gráfico rechaza una semilla corta, comprueba campo oculto/ventana protegida, selecciona 8 dígitos y periodo de 15 segundos y verifica que editar parámetros desmarca la aprobación. Compara el código con HMAC-SHA1 de la plataforma usando la semilla pública; tolera el cruce del segundo de lectura y observa un código diferente en la siguiente ventana. Pausar vacía el widget anterior y exige autenticación; el código no reaparece solo. Reemplazar abre la semilla vacía. Cancelar la retirada conserva el autenticador; confirmar y guardar/reabrir conserva su ausencia y la contraseña de la cuenta. El archivo configurado anterior sigue idéntico.

Las pruebas nativas verifican los 18 valores públicos RFC de tres algoritmos, tiempos posteriores a 2038, 6/8 dígitos, periodos, metadatos sin semilla, consulta sin cambios, respaldo/restauración con nueva frase, retirada lógica y conservación de copia anterior. Los intentos inválidos y cambios con propuesta pendiente no alteran la bóveda. Una prueba privada simula el vencimiento y demuestra que consultar códigos no renueva actividad; no se realizó la espera completa de cinco minutos en la interfaz de un teléfono.

No se midió cobertura de código ni se repitió una evaluación de vulnerabilidades de dependencias. Los helpers reproducibles son `apps/android/build-local-apk-windows.ps1`, `test-core-windows.ps1` (7 + 2 + 2) y `test-emulator-windows.ps1` (4), con APK de pruebas y sesión de emulador EYRAX propia. Los intentos fallidos y pruebas verdes iniciales no se suman a los 38 casos Rust ni a los cuatro gráficos finales.

Mapa local actualizado: 2351 nodos, 5165 relaciones y 130 comunidades (`work/graphify-android-totp-final.log`), visor `graphify-out/graph.html`. Emulador y servidor ADB aislado 60647 cerrados (`work/android-totp-cleanup.json`). No se probaron teléfono físico, QR, servicios reales ni API 26 en ejecución. La beta sigue incompleta y solo admite datos ficticios.

