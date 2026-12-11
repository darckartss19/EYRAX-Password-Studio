# Android: auditoría local de contraseñas

## Contrato y alcance

El puente móvil añade `audit()`, que utiliza la auditoría existente del núcleo Rust y devuelve únicamente `MobileAuditFinding { id, short, reused }`. Revisa las contraseñas vigentes de las cuentas activas: menos de 15 caracteres Unicode y coincidencia exacta con otra cuenta activa. Las versiones del historial y las entradas en papelera quedan fuera de esta consulta.

Es una lectura: no modifica contraseñas, revisiones, estado de guardado, archivos ni propuestas pendientes. Una sesión cerrada, suspendida o expirada debe autenticarse antes de obtener resultados. La operación registra actividad de usuario, como las demás consultas explícitas; no es una tarea de sondeo.

La pantalla permite revisar una cuenta concreta desde un resultado, limpiando búsqueda y ruta para que la cuenta sea visible. Ese acceso no cambia la contraseña: prepara un cambio mediante los formularios y la aprobación manual existentes. El diálogo se oculta al proteger la sesión y no se restaura automáticamente al reanudar.

La revisión explica su criterio y su límite: no consulta Internet, no usa un catálogo de filtraciones y no garantiza seguridad por ausencia de hallazgos. No se añade un campo `exposed = false` que pudiera confundirse con una comprobación de exposición realizada.

## Interacción

| Antes | Después | Motivo |
| --- | --- | --- |
| Sin revisión local en Android | Lista de cuentas con motivos de longitud/repetición | Identificar qué cuenta requiere revisión |
| Sin acceso desde un hallazgo | Abrir la cuenta y limpiar filtros de navegación | Encontrarla incluso si estaba fuera de la búsqueda |
| Posible interpretación de resultado vacío como garantía | Criterios y límites explícitos | Distinguir comprobaciones locales de una revisión de filtraciones |
| Conteo sin adaptación gramatical | Recurso plural para una o varias cuentas | Mantener etiquetas claras |

Se reutilizan botones de al menos 48 dp, texto de identidad y ubicación, motivos escritos y ventanas con protección de capturas. La descripción accesible de la acción incluye título, usuario y sitio para distinguir cuentas con títulos parecidos. No se añaden animaciones ni dependencias.

## Verificación

El RED por ausencia de la operación móvil está en `work/mobile-audit-red.log`; las dos pruebas nuevas pasaron inicialmente en `work/mobile-audit-green.log`. La regresión completa pasó: 16 pruebas móviles y 13 de sesión compartida, sin omisiones. Formato y Clippy con advertencias tratadas como errores pasaron. También pasaron 6 pruebas Kotlin contra Rust real y 2 de búsqueda/navegación. Los tres recorridos gráficos pasaron en 139,896 segundos: `OK (3 tests)` y tres estados de caso 0, en `work/android-audit-flow.log`.

Las pruebas nuevas cubren lectura sin efectos, detección de duplicados, longitud Unicode de 14/15 caracteres, estado de propuesta vigente antes de confirmación, exclusión del historial y papelera, reapertura, sesión cerrada/suspendida y conservación exacta de un archivo anterior. Los tests gráficos incluyen apertura desde una búsqueda que no contiene la cuenta elegida, privacidad del diálogo, protección al pausar y revisión posterior de hallazgos tras cambios aprobados.

Siguen pendientes catálogo de filtraciones en Android, medición de rendimiento y cancelación con bóvedas grandes, pruebas en teléfono físico, accesibilidad manual y revisión criptográfica externa. La beta sigue limitada a datos ficticios. No se ha realizado en esta entrega una nueva evaluación de vulnerabilidades de dependencias; no está instalado el comando adicional `cargo-audit`, y Gradle no ofrece una auditoría nativa equivalente en este proyecto.


## Compilación y revisión del candidato

Candidato `work/EYRAX-Android-v0.1.9-candidate.apk`, versión `0.1.9-local`, código 10; SHA-256 `A709573BE48C64FC226D814D7E5A433E91BC2BAA30E972C77EF5E4D76AA74F08`. Compilación completa en `work/android-audit-build.log`. Lint no encontró incidencias; firma de depuración y alineación de 16 KiB verificadas. El APK principal conserva solo el permiso interno de firma de AndroidX, sin Internet ni acceso general al almacenamiento; no incluye el proveedor sintético del APK de pruebas.

Se comprobaron las cuatro bibliotecas ELF empaquetadas, las arquitecturas ARM64/x86_64, los segmentos cargables alineados a 16 KiB y la exportación de `audit` y las tres operaciones de historial/cambio manual. El verificador reproduce la eliminación de símbolos de depuración con `llvm-strip --strip-unneeded`, compara el resultado con el APK y verifica la copia combinada contra las bibliotecas recién compiladas. Evidencia en `work/android-audit-native-review.json` y `work/android-audit-native-review.log`; verificador `work/verify-android-audit-apk.py`.

Los XML Kotlin se conservan en `work/android-audit-NativeVaultTest-results.xml` (6 casos contra DLL Rust real) y `work/android-audit-EntryBrowserTest-results.xml` (2 casos de metadatos). Las regresiones Rust se conservan en `work/mobile-audit-regression.log` y `work/mobile-audit-session.log`; análisis estático en `work/mobile-audit-clippy.log`. Los intentos RED y los dos casos verdes iniciales no se suman otra vez al total de 29.


## Entrega final verificada

Archivo entregado: `outputs/EYRAX-Android-local-v0.1.9-debug.apk`; guía `outputs/EYRAX-Android-local-v0.1.9-LEEME.txt`. Se extrajo el APK instalado en el emulador y se comprobó su coincidencia SHA-256 con el candidato antes de entregar la misma copia. Resumen de resultados: `work/android-audit-verification-summary.json`. Los APKs anteriores se conservaron.

| Comprobación | Resultado | Evidencia en `work/` |
| --- | --- | --- |
| Rust móvil y sesión | 16 + 13 aprobadas | `mobile-audit-regression.log`, `mobile-audit-session.log` |
| Formato y Clippy | PASS, advertencias tratadas como errores | `mobile-audit-clippy.log` |
| Kotlin/JVM contra Rust real y metadatos | 6 + 2 aprobadas | `android-audit-NativeVaultTest-results.xml`, `android-audit-EntryBrowserTest-results.xml` |
| Recorridos Android con bibliotecas reales | 3 aprobados, 139,896 s | `android-audit-flow.log` |
| Compilación y Lint | PASS; sin incidencias de Lint | `android-audit-build.log`, `android-audit-lint-results.txt` |
| Firma de depuración y alineación de 16 KiB | PASS | `android-audit-signature.log`, `android-audit-alignment.log` |
| Bibliotecas empaquetadas y exportaciones | Cuatro ELF verificadas; operación nueva en ambas arquitecturas | `android-audit-native-review.json` |
| Permisos y separación de proveedor de pruebas | Sin Internet/acceso general al almacenamiento; proveedor ausente del APK principal | `android-audit-permissions.log`, `android-audit-manifest.log` |

La prueba gráfica de auditoría crea dos cuentas con una contraseña ficticia repetida, guarda una copia y consulta desde una búsqueda que solo muestra una cuenta. Comprueba que la revisión abarca las dos, que el diálogo es una ventana protegida y que no hay valores ni campos de contraseña. Atrás conserva el estado guardado y los bytes del archivo. Pausar oculta los resultados; reanudar exige autenticación y no reabre el diálogo automáticamente.

Después abre una cuenta fuera del filtro, prepara y confirma un cambio manual y comprueba que solo queda una contraseña corta, sin repetición. Retira esa cuenta a papelera: la revisión queda vacía. Guarda, bloquea, reabre y vuelve a revisar; la copia anterior permanece idéntica. Los otros dos recorridos conservan la cobertura de historial, aprobación nueva tras pausa, búsqueda/grupos, propuestas generadas, papelera, fallos de documentos y recuperación autenticada.

No se midió cobertura de código. Se conservan `apps/android/build-local-apk-windows.ps1`, `test-core-windows.ps1` (6 + 2 casos) y `test-emulator-windows.ps1` (3 casos). La ejecución requiere el APK de pruebas y una sesión de emulador EYRAX propia con ADB aislado; no deben reutilizarse los metadatos de una sesión cerrada.

Mapa local actualizado: 2282 nodos, 4972 relaciones y 131 comunidades (`work/graphify-android-audit.log`); visor `graphify-out/graph.html`. Emulador propio y servidor aislado 60637 cerrados (`work/android-audit-cleanup.json`).

La compilación ARM64 y la revisión de sus exportaciones no sustituyen un teléfono físico. Siguen pendientes ese dispositivo, Android API 26 en ejecución, catálogo de filtraciones móvil, medición/cancelación con bóvedas grandes, accesibilidad manual, otras funciones de la beta y revisión criptográfica externa.
