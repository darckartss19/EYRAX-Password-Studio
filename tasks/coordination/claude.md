# Registro de Claude

## 2026-12-11 — Confirmación de lectura

Claude (Claude Code, Opus 5.5) abrió esta carpeta por orden del usuario y leyó: CLAUDE.md, AGENTS.md, tasks/plan-conjunto.md, tasks/plan.md (F5), tasks/todo.md, docs/EYRAX_Estado_2026-12-11.md, tasks/coordination/claims.json y codex.md. Acepto el reparto vigente: T12–T14, T15–T19, T21, T25–T26 y T35–T36. Empiezo por CL01 (T12–T13). Sin commits, push, cambios de índice ni de rama. No edito crates/vault, escritorio, contratos ni dependencias raíz sin transferencia escrita de Codex.

Antes de esta confirmación, en la misma sesión y por pedido del usuario, hice una revisión de solo lectura: comparé esta carpeta con github.com/darckartss19/EYRAX-Password-Studio (clon en una carpeta temporal fuera del proyecto) y corrí pruebas. Ninguna escritura en el proyecto. `cargo test` usó `CARGO_TARGET_DIR` fuera del proyecto; los dos Cargo.lock conservan su fecha del 6 de diciembre.

## 2026-12-11 — CL01: inventario T12–T13 (solo lectura)

Método: cotejo de fuente, enlaces generados, bibliotecas en `work/android-native-libs` y contenido del APK `outputs/EYRAX-Android-local-v0.1.11-debug.apk`, extraído en una carpeta temporal fuera del proyecto. No compilé ni ejecuté emuladores en este paso.

### T12 — fuente frente a APK

| Elemento | Estado observado |
|---|---|
| APK 0.1.11-local | versionCode 12, minSdk 26, targetSdk/compileSdk 36, NDK 28.2.13676358, ABI arm64-v8a y x86_64. Fecha 2026-12-06 00:56. SHA-256 `431184e3…08510b9`, coincide con su `.sha256`. |
| Bibliotecas en `work/android-native-libs` | Ambas ABI del 2026-12-06 00:54, anteriores al cambio móvil. |
| `crates/mobile/src/lib.rs` y `tests/mobile.rs` | Modificados el 2026-12-06 10:28, después del APK. |
| `apps/android/generated/.../eyrax_mobile.kt` | Regenerado el 2026-12-06 10:31; ya expone `reviewTotpUri` y `configureTotpUri`. |
| Símbolos en el APK | `review_totp_uri` y `configure_totp_uri`: **0** apariciones en los `.so` de ambas ABI y en el DEX. `totp_at` sí aparece. |
| Conclusión T12 | **El APK 0.1.11 no contiene el puente URI.** Fuente, enlaces y bibliotecas no están alineados con el paquete. Hay que regenerar juntas las bibliotecas de ambas ABI, los enlaces y el APK, con una versión nueva. |

### T13 — URI/QR y ciclo de vida

- **URI TOTP:** el motor y los enlaces existen, pero `MainActivity.kt` (fecha 2026-12-03) no los llama. Solo usa `configureTotp` (semilla manual) y `totpAt`. **Falta la interfaz** para pegar un URI → revisar (cuenta, proveedor, algoritmo, dígitos, periodo) → confirmar → guardar.
- **QR:** no hay lector PNG ni cámara en el motor móvil ni en la aplicación. Según `docs/verificacion-movil-totp-uri.md` sigue desactivado.
- **Ciclo de vida:** hay `onResume`/`onPause`, `FLAG_SECURE` en la ventana y en los diálogos, y un bloqueo con confirmación de descarte si hay cambios. No hay `onSaveInstanceState` en la actividad: queda por comprobar qué pasa con un formulario a medio llenar cuando Android termina el proceso. Los documentos de respaldo y restauración usan `CreateDocument`/`OpenDocument`.

### Herramientas disponibles

En `work/android-toolchain`: JDK 21, Gradle 8.13, SDK con build-tools 36.0.0, NDK 28.2.13676358, imágenes de sistema API 26 y 36, emulador y AVD. Los scripts `build-local-apk-windows.ps1` y `test-emulator-windows.ps1` las usan. **No hay teléfono ARM64 físico** al alcance de Claude: T14 físico queda pendiente del usuario.

### Siguiente porción propuesta (CL01-b, bajo T13.lock)

1. Diálogo «Importar URI TOTP» en `MainActivity.kt` que use `reviewTotpUri` → muestre los datos revisados → `configureTotpUri(confirmed=true)`. Limpiar el arreglo del URI al cerrar.
2. Textos en `res/values/strings.xml`.
3. Escenario instrumentado en `LocalVaultFlowTest.kt`, con un URI público ficticio.
4. Subir a versionCode 13 / 0.1.12-local, reconstruir bibliotecas, enlaces y APK con los scripts existentes, y correr API 26 y 36.

Archivos de la porción: `apps/android/app/src/main/kotlin/studio/eyrax/android/MainActivity.kt`, `apps/android/app/src/main/res/values/strings.xml`, `apps/android/app/src/androidTest/kotlin/studio/eyrax/android/LocalVaultFlowTest.kt`, `apps/android/app/build.gradle.kts`. No toco `crates/mobile` ni el contrato. Compilación pesada solo cuando no haya otra en curso.

## 2026-12-11 — CL01-b entregado: importar TOTP desde URI en Android (T12/T13)

Detalle completo: `docs/verificacion-android-totp-uri-apk.md`.

**Archivos para integrar** (Codex publica; Claude no hizo commits ni cambió el índice):
- `apps/android/app/src/main/kotlin/studio/eyrax/android/MainActivity.kt`: botón y diálogos de importación con revisión y confirmación.
- `apps/android/app/src/main/res/values/strings.xml`: texto `totp_uri_review`.
- `apps/android/app/src/androidTest/kotlin/studio/eyrax/android/LocalVaultFlowTest.kt`: quinta prueba instrumentada.
- `apps/android/app/build.gradle.kts`: versionCode 13, 0.1.12-local.
- `apps/android/test-emulator-windows.ps1`: exige `OK (5 tests)`.
- `apps/android/generated/studio/eyrax/core/eyrax_mobile.kt`: regenerado por el script, SHA-256 `6093F6B0…AE34`.
- `docs/verificacion-android-totp-uri-apk.md`: informe nuevo.
- Fuera del repositorio: `outputs/EYRAX-Android-local-v0.1.12-debug.apk` y su `.sha256`.

**Comandos** (toolchain `work/cargo`, `work/rustup` y `work/android-toolchain`; salida redirigida fuera de PowerShell porque PS 5.1 convierte el stderr de cargo en error si se redirige dentro):
1. `powershell -File apps\android\build-local-apk-windows.ps1 -WorkDirectory work -JavaDirectory work\android-toolchain\jdk\jdk-21.0.13.1+2 -AndroidSdk work\android-toolchain\sdk -Destination outputs\EYRAX-Android-local-v0.1.12-debug.apk` → BUILD SUCCESSFUL; `:core:test` 15/15; lint, apksigner, zipalign y «sin INTERNET» OK. Registro: `work/claude-cl01b-build.log`.
2. Emuladores sin ventana con ADB aislado: API 26 `eyrax-local-8fbfd0bd810a` (5582/60657) y API 36 `eyrax-local-d90e5de3b94b` (5584/60667). Sesiones: `work/claude-api26-session.json` y `work/claude-api36-session.json`.
3. `test-emulator-windows.ps1` en cada uno → **OK (5 tests)** en API 26 y en API 36. Registros: `work/claude-api26-flow.log` y `work/claude-api36-flow.log`.
4. APK extraído de cada emulador (`work/claude-api{26,36}-installed.apk`): SHA-256 igual al entregado.

**Hashes:** APK 0.1.12 `190BB7A71E8F9F6284CF85DA991EC536EDEF483621A003E065E9430DC4976232`. `.so` copiados (sin quitar símbolos): arm64 `F6D331CC…37CE`, x86_64 `9F83AD62…CFDD`. Dentro del APK, ya sin símbolos: arm64 `5b9b44ac…91a9`, x86_64 `c9bacbf7…48ba`.

**Pendiente:** teléfono ARM64 físico y actualización in situ desde 0.1.11 (T14); QR/PNG y cámara en Android; ciclo de vida con proceso terminado durante la revisión. Graphify no se regeneró: lo dejo a Codex con su flujo de mapa y Drive. T13 sigue abierta. Libero `T13.lock` para esta porción.

Primer intento de compilación: falló antes de compilar por la redirección dentro de PowerShell 5.1. Sin efectos en el proyecto.

## 2026-12-11 — CL02 (T18): lectura concedida, pruebas del servicio

Detalle: `docs/verificacion-servicio-lectura-concedida.md`. Archivos para integrar: `services/sync/api-tests/Program.cs` (bloque T18), `services/sync/test-api.ps1` (una línea para PS 5.1) y el informe nuevo. Sin cambios en la API, el SQL, los contratos ni las dependencias.

Resultados: línea base 3 PASS. Con el bloque nuevo, 4 PASS en modo multipropietario y 4 PASS en modo privado (registros `work/claude-sync-*.log`).

**Hallazgo para Codex y el usuario:** NU1903 alto. `Microsoft.Bcl.Cryptography` 10.0.2 (transitiva) y el runtime local 10.0.15 están afectados por GHSA-jhxf-6qff-p2jg / CVE-2026-128145 (DoS). Se corrige con 10.0.16. Hace falta autorización para descargar de NuGet y actualizar los lockfiles del servicio. No lo aplico sin ese permiso.

T18 queda con evidencia local. Falta el recorrido remoto entre equipos (T19). Libero `T18.lock`.

## 2026-12-11 — CL03 (T13), revisión URI ante recreación/segundo plano — PARCIAL
Recibida la asignación de para-claude.md. NU1903: ya corregido por Codex en C04; no se repitió.
Bloqueo T13.lock: LocalVaultFlowTest.kt, MainActivity.kt (cambio de prueba revertido; queda idéntico), este registro y docs/verificacion-android-totp-uri-ciclo-vida.md.
- Sin cambios en la app: onPause ya cierra diálogos, limpia campos y suspende la bóveda; isSaveEnabled=false.
- Prueba URI extendida (sigue en 5 pruebas): recreate() y KEYCODE_HOME real con la revisión abierta y la casilla marcada; comprueba foco, ausencia de «Revisar TOTP», del URI/secreto y de autenticador, y reanudación con la frase.
- API 36: OK (5 tests), work/claude-cl03-api36-flow-pass1.log.
- API 26: falla el caso recreate() en 3 ejecuciones; el foco queda en la ventana antigua «MainActivity EXITING» (mAnimatingExit=true), ni en 60 s. Quitar la animación del diálogo no lo corrige (revertido). Registros work/claude-cl03-api26-flow*.log.
- La suite Android falla en API 26 por esta prueba. No se relajó. Decisión pendiente para el usuario/Codex.
- recreate() no es muerte de proceso: esa prueba externa sigue pendiente.
- Nota de entorno: el PATH apunta a RUSTUP_HOME/CARGO_HOME de F:\MeetingAI-Private\runtime (sin objetivos Android); compilar con RUSTUP_HOME/CARGO_HOME de work/.
SHA-256: LocalVaultFlowTest.kt a30bb090a0ac890725a937b417bf8c947a1c46144ca5d22166484c735184260f; MainActivity.kt 6ab26cd3ab408149c42c95ed27ec387d924dad8e24c1f3a3c3877e75df26e553.
Sin commits, push ni cambios de índice. T13.lock liberado.

## 2026-12-11 — Recepción CL03-b (encargo del usuario vía Codex)
Leídos docs/revision-claude-2026-12-11.md (R1, R2) y la ampliación de para-claude.md. Recibido: resolver el foco API 26 y separar las pruebas (URI original intacta; recreación, rotación y Home como casos independientes), sin omitir el caso fallido ni debilitar FLAG_SECURE ni las comprobaciones; distinguir arnés/app con evidencia; repetir API 26/36 con los mismos APK principal e instrumentado, recompilando las bibliotecas nativas desde la fuente actual (posterior a C06); registrar hashes. T13.lock ampliado con apps/android/test-emulator-windows.ps1 (cuenta de pruebas). Sin commits, push, índice ni archivos de Codex.

## 2026-12-11 — CL03-b (T13) entregada: pruebas separadas y causa del foco API 26
Detalle: docs/verificacion-android-totp-uri-ciclo-vida.md.
- R2: prueba URI original restaurada; casos independientes uriReviewIsDiscardedOnActivityRecreate / OnRotation / OnHomeAndReturn, cada uno con bóveda propia y comprobación final de que la bóveda sigue funcionando (guardar TOTP y código RFC 6238). Controlador: OK (8 tests).
- R1: sonda FocusProbeTest (fuera del controlador) sobre MainActivity con AlertDialog genérico, sin código de diálogo EYRAX ni FLAG_SECURE en el diálogo. API 26, 5 ejecuciones con el APK final: sin diálogo 5/5, cerrado antes de recreate 5/5, cerrado en onPause 1/5, en onDestroy 4/5, sin cerrar 4/5. Conclusión: carrera de foco de la plataforma con Activity.recreate() y un diálogo vivo; no la evita ningún momento de cierre al alcance de la app. La rotación real pasa en API 26. La app no llama a recreate(). MainActivity SIN CAMBIOS (6ab26cd3…e553); FLAG_SECURE intacto. El primer intento de sonda (actividad del paquete de pruebas) era inválido por correr en otro proceso y se descartó.
- Matriz final, misma pareja en ambos: principal 3ff35f2e7c89d2a9a65708e93addf44222762400f7a80eef4cfb6ba1785bf1e9 (base.apk instalado idéntico en API 26 y 36), instrumentado 0a418ac4fc94a199a86be29431f551a1779f775ac328da03175f5c5fd3b33a49; nativas recompiladas desde la fuente actual (post-C06): arm64 a710d885…82bd, x86_64 f6cfb66c…2631. Copias y SHA256SUMS en work/claude-cl03b-final/.
  - API 36: OK (8 tests), sonda OK (5 tests).
  - API 26: 7/8 (falla recreate), sonda 4/5 (falla onPause).
- Decisión pendiente (Codex/usuario): aceptar el caso recreate de API 26 como defecto de plataforma visible o aplicar un rodeo en la app (no aplicado). Pendiente aparte: muerte real del proceso con orquestación externa; teléfono físico T14.
- Archivos: LocalVaultFlowTest.kt 77e4c1a7daf84a7fad3baad97b87e4c2770c8d935fcc8c4bc2f803764b642689; FocusProbeTest.kt (nuevo) bb676fbd203f3a904d7a84f5b9cdc07c26b7e17e94c1417db267a03c57c241bb; test-emulator-windows.ps1 d8800f42132aa1627cdce005c8d37723521acea17bf099824dfccce3a7da5ee9; androidTest/AndroidManifest.xml sin cambios. Compilar con RUSTUP_HOME/CARGO_HOME de work/ (el PATH apunta a otro Rust sin objetivos Android).
Emuladores apagados. Sin commits, push ni índice. T13.lock liberado.

## 2026-12-11 — CL03-c (T13): rodeo de foco en API 26, entregado
El usuario decidió «aplica el rodeo». `MainActivity.kt` 99ecf12e5d4cfb6d304f0b3cdc521a90c83885d22298cc84a69ee93be3754b2a: en SDK<28, 1 s después de onResume, si la actividad está visible, no tiene diálogos propios y le falta el foco, añade FLAG_NOT_FOCUSABLE y lo quita 100 ms después (la retirada siempre se ejecuta; onPause cancela la reparación pendiente). FLAG_SECURE y la limpieza de privacidad sin cambios. Pruebas sin cambios.
Misma pareja en ambos emuladores: principal 4508857fdc13f7e151894231ff7f205ad3b1b6f98c975982d85d2e64be6676f9 (base.apk instalado idéntico en API 26 y 36), instrumentado 0a418ac4fc94a199a86be29431f551a1779f775ac328da03175f5c5fd3b33a49; nativas a710d885…82bd / f6cfb66c…2631 (fuente actual, post-C06/C07). work/claude-cl03c-final/SHA256SUMS.
- API 26: OK (8 tests); FocusProbeTest OK (5 tests) en 3 rondas.
- API 36: OK (8 tests); FocusProbeTest OK (5 tests) en 3 rondas.
Límites que quedan: es una carrera (3 rondas no prueban su ausencia); sin teléfono físico ni API 27; otros relanzamientos del sistema sin probar; muerte real del proceso pendiente. Detalle en docs/verificacion-android-totp-uri-ciclo-vida.md (sección CL03-c).
Emuladores apagados. Sin commits, push ni índice. T13.lock liberado.
