# Android: cambio manual e historial de contraseñas

## Cambio y contrato

La bóveda móvil expone tres operaciones nuevas mediante enlaces UniFFI generados: `passwordHistory(id)` devuelve solo revisiones; `proposeReplacement(id, bytes)` prepara una contraseña UTF-8 introducida por el propietario; `proposeHistory(id, revision)` prepara una versión anterior. Las dos últimas devuelven bytes para la revisión privada y dejan pendiente la propuesta. Ninguna aplica el cambio ni incrementa la revisión sin `finish(true)`.

El historial conserva el límite existente de 20 versiones por entrada. El número identifica la revisión en la que la contraseña dejó de estar vigente. Elegir una versión anterior sigue pasando por la confirmación manual del cambio en el sitio. La lista de revisiones no incluye contraseñas. El formato cifrado EYRAX01 no cambia.

Las operaciones nuevas rechazan una sesión cerrada o suspendida y entradas retiradas. Una propuesta pendiente impide preparar otra manual, histórica o generada; este último bloqueo también se añade al puente móvil del generador. Los intentos inválidos conservan la revisión y la propuesta vigente. El motor valida UTF-8, contraseña no vacía, tamaño máximo de 1024 bytes y ausencia de caracteres de control.

Mientras haya una propuesta pendiente, el puente móvil también rechaza añadir entradas, guardar otra copia y bloquear sin descarte explícito. Una sesión suspendida exige reanudación o descarte explícito para cerrarla. Bloquear una sesión ya cerrada sigue siendo una operación sin efectos. La prueba nueva de mutación reproduce la pérdida de propuesta al añadir una entrada antes de aplicar estos controles.

## Interfaz

Se ofrecen «Introducir contraseña manual» e «Historial de contraseñas» junto a las acciones de la cuenta. El cambio manual exige repetir el valor y usa el diálogo existente de revisión, con casilla de confirmación inicialmente desmarcada. La lista histórica muestra primero las revisiones más recientes; una lista vacía lo explica. Los diálogos y campos usan la protección de capturas y exclusión de estado guardado existentes. Las matrices de bytes que cruzan la interfaz se limpian al terminar; esto no representa una garantía de borrado de toda cadena del entorno Android/JVM.

| Antes | Después | Motivo |
| --- | --- | --- |
| Solo propuestas del generador desde Android | Propuesta de contraseña introducida manualmente | Registrar un cambio realizado fuera del generador sin aprobarlo automáticamente |
| Sin acceso al historial desde Android | Lista de revisiones y propuesta de una versión elegida | Recuperar una versión con revisión y aprobación explícitas |
| El puente del generador podía reemplazar una propuesta pendiente | Rechazo mientras haya una propuesta sin resolver | Conservar la revisión pendiente al alternar métodos de cambio |
| Añadir una cuenta o bloquear sin descarte podía retirar una propuesta desde el puente | Rechazo en el motor mientras esté pendiente; guardado también bloqueado | Aplicar el mismo contrato que la interfaz a las llamadas directas |
| Mensaje genérico de frases distintas en el formulario nuevo | «Las contraseñas no coinciden» junto a los campos | Explicar la corrección necesaria antes de preparar la propuesta |

Los controles mantienen etiquetas completas, botones de 48 dp y separación de 8 dp; no se añaden animaciones ni dependencias. La confirmación se reinicia tras cerrar o proteger el diálogo.

## Estado de verificación

La regresión Rust final pasó: 14 pruebas del paquete móvil (`work/mobile-history-final-regression.log`) y 13 de sesión compartida (`work/mobile-history-session.log`). El archivo de sesión compartida no cambió durante los controles adicionales del puente móvil. Formato y Clippy con advertencias tratadas como errores pasaron (`work/mobile-history-final-clippy.log`). Las 5 pruebas Kotlin contra Rust real y las 2 de búsqueda/navegación pasaron; se conservaron los XML finales en `work/android-history-NativeVaultTest-results.xml` y `work/android-history-EntryBrowserTest-results.xml`. Los dos recorridos gráficos pasaron: `OK (2 tests)`, 200,194 segundos, dos estados de caso 0, en `work/android-history-flow.log`. Se conservan el RED por métodos móviles ausentes (`work/mobile-history-red.log`) y la regresión real del generador que reemplazaba la propuesta (`work/mobile-history-pending-red.log`).

El RED de mutación está en `work/mobile-history-mutation-red.log`. La primera compilación completa (`work/android-history-build.log`, APK candidato SHA-256 `94878394E0FAB9B32CA768C8B11D942298281F46CCFEB892B69A95F3AF54F55E`) pasó antes de incorporar los controles adicionales de añadir/guardar/bloquear. Ese candidato no es la entrega final: se recompilan y verifican las bibliotecas y pruebas tras esos cambios.

No se considera completa la beta. Siguen pendientes otras funciones móviles, pruebas físicas, accesibilidad manual y revisión criptográfica externa. Solo se usan datos ficticios.


## APK candidato final y revisión de empaquetado

Candidato `work/EYRAX-Android-v0.1.8-final-candidate.apk`, versión `0.1.8-local`, código 9. SHA-256: `886AFEAEC77DFB4845FCCD9027BEF3D1987D798F98D71FCC767226250E8871C9`. Compilación completa: `work/android-history-final-build.log`. Lint no encontró incidencias (`work/android-history-lint-results.txt`). Firma y alineación de 16 KiB verificadas en `work/android-history-signature.log` y `work/android-history-alignment.log`.

Se inspeccionaron las cuatro bibliotecas ELF empaquetadas, en ARM64 y x86_64: máquina correcta, segmentos cargables alineados a 16 KiB y exportación de las tres operaciones nuevas en ambas bibliotecas Rust. Android elimina símbolos de depuración al empaquetar; el verificador reproduce esa transformación con `llvm-strip --strip-unneeded` y compara sus hashes con el APK, además de comprobar la copia combinada contra la biblioteca recién compilada. Evidencia: `work/android-history-native-review.json`, `work/android-history-native-review.log` y `work/verify-android-history-apk.py`.

El paquete principal no incluye el proveedor de fallos del APK de pruebas. Solo conserva el permiso interno de firma de AndroidX, sin Internet ni acceso general al almacenamiento (`work/android-history-manifest.log`, `work/android-history-permissions.log`). No se han añadido dependencias ni cambiado primitivas criptográficas.

## Preparación del emulador

El primer intento gráfico no llegó a las interacciones previstas de las pruebas: una ventana «System UI isn't responding» impedía que la actividad obtuviera foco. Se conservan `work/android-history-flow-systemui-anr.log`, `work/android-history-system-dialog.xml` y los estados de foco `work/android-history-systemui-focus-before.log` / `work/android-history-systemui-focus-after.log`. Se pulsó «Wait» únicamente en el emulador propio y se verificó que el foco volvía al lanzador; después se ejecutó el mismo APK sin modificarlo. El helper de emulador ahora rechaza ese bloqueo antes de instalar o ejecutar pruebas. Esa comprobación de preparación no sustituye las pruebas de la aplicación.


## Entrega verificada

Archivo entregado: `outputs/EYRAX-Android-local-v0.1.8-debug.apk`. Se extrajo el APK instalado en el emulador y se comprobó su coincidencia SHA-256 con el candidato final antes de copiarlo a la entrega. La guía es `outputs/EYRAX-Android-local-v0.1.8-LEEME.txt`; el resumen reproducible de resultados está en `work/android-history-verification-summary.json`. Se conservaron los APKs anteriores.

| Comprobación | Resultado | Evidencia en `work/` |
| --- | --- | --- |
| Rust móvil, versión final | 14 aprobadas | `mobile-history-final-regression.log` |
| Sesión compartida | 13 aprobadas; fuente sin cambios en los controles móviles posteriores | `mobile-history-session.log` |
| Formato y análisis Rust | PASS; Clippy sin advertencias | `mobile-history-final-clippy.log` |
| Kotlin/JVM contra DLL Rust real | 5 aprobadas | `android-history-NativeVaultTest-results.xml` |
| Búsqueda y navegación por metadatos | 2 aprobadas | `android-history-EntryBrowserTest-results.xml` |
| Recorridos Android con las bibliotecas reales | 2 aprobados, 200,194 s | `android-history-flow.log` |
| Compilación, Lint, firma y alineación | PASS; Lint sin incidencias | `android-history-final-build.log`, `android-history-lint-results.txt`, `android-history-signature.log`, `android-history-alignment.log` |
| Detección de bloqueo de preparación | Distingue el estado bloqueado y el resuelto | `android-history-readiness-check.log` |

La prueba gráfica nueva crea una cuenta ficticia, consulta un historial vacío, rechaza contraseñas repetidas distintas y comprueba campos ocultos, sin estado guardado y ventanas protegidas. Marca la aprobación y cierra con Atrás: la contraseña vigente se conserva y la propuesta sigue pendiente. Sale a segundo plano, reanuda y comprueba que la aprobación está desmarcada. Confirma el cambio manual, propone una versión histórica y la descarta sin aplicarla; después la propone de nuevo, confirma, guarda y reabre, comprobando la contraseña y ambas revisiones. El recorrido anterior mantiene búsqueda, grupos, propuestas generadas, papelera, fallos de proveedor, respaldo y recuperación autenticada.

Las pruebas Rust añaden Unicode, UTF-8 inválido, vacío, controles, exceso de tamaño, ID/revisión inexistentes, retención de 20 versiones, entradas retiradas, protección de propuestas frente a otras operaciones, interoperabilidad con un segundo cliente de escritorio y conservación exacta de un archivo anterior. El historial sobrevive a respaldo/restauración con frase independiente y nuevo secreto maestro. Los intentos RED y primeras pruebas verdes no se suman de nuevo a los 27 casos.

No se midió cobertura de código. Para reproducir se conservan `apps/android/build-local-apk-windows.ps1`, `test-core-windows.ps1` (5 + 2 casos) y `test-emulator-windows.ps1` (2 casos), con las herramientas y la sesión de emulador propia requeridas. No deben reutilizarse metadatos de una sesión cerrada.

Mapa local actualizado: 2259 nodos, 4897 relaciones y 129 comunidades; `work/graphify-android-history-final.log`, visor `graphify-out/graph.html`. Emulador propio y servidor ADB aislado 60627 cerrados; evidencia en `work/android-history-cleanup.json`.

Siguen pendientes teléfono ARM64 físico, Android API 26 en ejecución, accesibilidad manual, otras funciones móviles, passkeys y revisión criptográfica externa. La compilación ARM64 y sus exportaciones no equivalen a una prueba en teléfono. La beta sigue limitada a datos ficticios.
