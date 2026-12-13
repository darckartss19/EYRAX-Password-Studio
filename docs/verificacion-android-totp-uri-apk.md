# Android 0.1.12-local: importar TOTP desde URI

Fecha: 11 de diciembre de 2026. Autor: Claude (porción CL01-b de T12–T13). Solo datos ficticios y la semilla pública de RFC 6238.

## Problema de partida

El APK 0.1.11-local (SHA-256 `431184E3…08510B9`) se generó el 2026-12-06 a las 00:56, antes del cambio del puente móvil de las 10:28. Sus bibliotecas y su DEX no contienen `review_totp_uri` ni `configure_totp_uri`, y la interfaz no los usaba.

## Cambio

- `MainActivity.kt`: botón «Importar TOTP desde URI» en la ficha de la entrada.
  1. Campo enmascarado para el URI → `reviewTotpUri`, que no modifica la bóveda.
  2. Diálogo «Revisar TOTP» con proveedor, cuenta, algoritmo, dígitos y periodo, más el aviso de que proveedor y cuenta los define el origen.
  3. «Guardar TOTP» solo se habilita al marcar la confirmación → `configureTotpUri(confirmed = true)`.
  4. Los bytes UTF-8 del URI se crean y se borran en el hilo de trabajo en cada llamada. El `String` del campo no puede borrarse, igual que la semilla del formulario manual. Los diálogos conservan `FLAG_SECURE` y la exclusión de autocompletado.
- `strings.xml`: texto `totp_uri_review`.
- `build.gradle.kts`: versionCode 13, versionName 0.1.12-local.
- `test-emulator-windows.ps1`: ahora exige `OK (5 tests)`.
- `generated/.../eyrax_mobile.kt`: regenerado por el script (SHA-256 `6093F6B0…AE34`).
- Sin cambios en `crates/mobile`, `crates/vault`, contratos ni dependencias.

## Prueba nueva

`LocalVaultFlowTest.totpUriIsReviewedBeforeSavingAndCancelLeavesNoAuthenticator`:

- Un URI inválido no abre la revisión.
- El URI válido queda enmascarado, fuera del estado guardado y con `FLAG_SECURE`.
- La revisión muestra «Proveedor: Example», «Cuenta: alice», «Dígitos: 8» y «Periodo: 15 s», con «Guardar TOTP» deshabilitado.
- Cancelar con Atrás no crea autenticador.
- Tras confirmar y guardar, el código mostrado coincide con un HMAC-SHA1 independiente de la plataforma.

## Resultados

| Comprobación | Resultado |
|---|---|
| `build-local-apk-windows.ps1`: enlaces, bibliotecas arm64-v8a/x86_64, assembleDebug, assembleDebugAndroidTest, lintDebug, `:core:test` | BUILD SUCCESSFUL en 2 min 28 s; 15 pruebas Kotlin/JNA aprobadas; apksigner, zipalign y «sin INTERNET» aprobados. Registro: `work/claude-cl01b-build.log`. |
| APK entregado | `outputs/EYRAX-Android-local-v0.1.12-debug.apk`, SHA-256 `190BB7A71E8F9F6284CF85DA991EC536EDEF483621A003E065E9430DC4976232`; aapt2: versionCode 13, minSdk 26, compileSdk 36. |
| Símbolos en el APK | `review_totp_uri` y `configure_totp_uri` presentes en `libeyrax_mobile.so` de ambas ABI; `reviewTotpUri`, `configureTotpUri` y el texto del botón en el DEX. Los `.so` del APK difieren por hash de `work/android-native-libs` porque Gradle les quita los símbolos de depuración al empaquetar. |
| Emulador API 26 x86_64 (`eyrax-local-8fbfd0bd810a`, ADB aislado 60657) | **OK (5 tests)**, 129 s. APK instalado = APK entregado (mismo SHA-256). Registro: `work/claude-api26-flow.log`. |
| Emulador API 36 x86_64 (`eyrax-local-d90e5de3b94b`, ADB aislado 60667) | **OK (5 tests)**, 129 s. APK instalado = APK entregado. Registro: `work/claude-api36-flow.log`. |

Claude arrancó ambos emuladores sin ventana y los apagó con `emu kill` al terminar.

## Límites

- Prueba en emulador x86_64. **No se probó en un teléfono ARM64 físico** (T14), ni la actualización in situ desde 0.1.11 con la misma firma.
- APK debug con firma de prueba. No es la beta completa.
- QR/PNG y cámara siguen sin implementar en Android.
- Falta probar el ciclo de vida con el diálogo de revisión abierto cuando Android termina el proceso. Al reanudar, la sesión pide de nuevo la frase y los diálogos se limpian por el mecanismo existente, pero esta prueba no cubre ese caso.
