# CL03 / CL03-b (T13): revisión de URI TOTP ante recreación, rotación y segundo plano

Fecha: 2026-12-11. Autor: Claude. Solo emuladores y datos ficticios. Responde a R1 y R2 de `docs/revision-claude-2026-12-11.md`.

## Estado

- **Resuelto con el rodeo CL03-c** (ver al final). Misma pareja de APK: **OK (8 tests)** y sonda **OK (5 tests)** en 3 rondas, tanto en API 26 como en API 36.
- Causa: carrera de foco de Android 8 al hacer `Activity.recreate()` con **cualquier** diálogo vivo. Se reproduce con un `AlertDialog` genérico, sin código de diálogo de EYRAX y sin `FLAG_SECURE` en el diálogo. Ningún momento de cierre al alcance de la app la evita (ver sonda). La app no llama a `recreate()`, y la rotación real pasaba en API 26 incluso sin el rodeo.
- `FLAG_SECURE`, exclusión de autocompletado e `isSaveEnabled=false` intactos.
- `recreate()` es recreación dentro del mismo proceso. **No se probó la muerte real del proceso**, que queda como prueba aparte con orquestación externa.
- Las secciones siguientes, hasta «Pendiente», describen el estado de CL03-b antes del rodeo.

## Mecanismo existente

`onPause` cierra todos los diálogos registrados, limpia los campos, suspende la bóveda (`app.protect()`) y muestra «Sesión oculta». Los campos usan `isSaveEnabled = false` y no hay `onSaveInstanceState`. El diálogo de revisión es un `AlertDialog` que Android no restaura.

## Pruebas (R2): casos independientes

En `LocalVaultFlowTest`:

| Prueba | Qué comprueba |
|---|---|
| `totpUriIsReviewedBeforeSavingAndCancelLeavesNoAuthenticator` | La prueba URI original, restaurada tal como se publicó en CL01-b. |
| `uriReviewIsDiscardedOnActivityRecreate` | `ActivityScenario.recreate()` (`Activity.recreate()` del lado del cliente). |
| `uriReviewIsDiscardedOnRotation` | Rotación real con `UiAutomation.setRotation(FREEZE_90)`, que relanza la actividad por el sistema. Exige una instancia nueva y libera la rotación en `finally`. |
| `uriReviewIsDiscardedOnHomeAndReturn` | `KEYCODE_HOME` real y regreso a la misma tarea. |

En los tres casos nuevos el ayudante `uriReviewLifecycle` hace lo mismo:

1. Crea una bóveda ficticia propia.
2. Abre una revisión con la casilla confirmada y sin guardar.
3. Aplica el evento.
4. Comprueba lo siguiente:
   - foco de ventana (si falla, vuelca `dumpsys window`);
   - aparece «Reanudar sesión»;
   - no aparece «Revisar TOTP»;
   - ningún `TextView` muestra `otpauth` ni el secreto;
   - la bóveda se reanuda con la frase;
   - no hay autenticador.
5. Comprueba que la bóveda sigue funcionando: guarda una revisión nueva y valida el código con la referencia RFC 6238.

El controlador `test-emulator-windows.ps1` exige ahora exactamente `OK (8 tests)`.

## Sonda de causa: arnés/plataforma frente a app

`FocusProbeTest` es solo diagnóstico y queda fuera del controlador. Corre sobre `MainActivity`, porque una actividad del paquete de pruebas se ejecuta en otro proceso: el primer intento lo rechazó con `resolved to different process`, y esos resultados se descartaron. Usa un `AlertDialog` genérico, sin código de diálogo de EYRAX ni `FLAG_SECURE` en el diálogo, y después llama a `recreate()`.

| Variante | API 26 (cinco ejecuciones con el APK instrumentado final: `claude-cl03b-api26-probe3*.log` y `claude-cl03b-final-api26-probe.log`) | API 36 |
|---|---|---|
| Sin diálogo (control) | 5/5 | OK |
| Diálogo cerrado **antes** de `recreate()` | 5/5 | OK |
| Diálogo cerrado en `onPause` (patrón de EYRAX) | 1/5 | OK |
| Diálogo cerrado en `onDestroy` | 4/5 | OK |
| Diálogo sin cerrar (lo cierra la plataforma, con aviso de ventana filtrada) | 4/5 | OK |

Lo observado en el volcado de API 26 (`work/claude-cl03-api26-focus-dump.txt`):

- `mCurrentFocus` apunta a una ventana `MainActivity EXITING` que **ya no figura en la lista de ventanas**.
- La ventana nueva es visible, tiene superficie y ya es `mInputMethodTarget`.
- El gestor de ventanas no recalcula el foco.

No depende de lentitud: con 60 s de espera tampoco se recupera. Quitar la animación de salida del diálogo tampoco lo corrige, y ese cambio se revirtió.

Conclusión que permiten los datos: el disparador es que haya un diálogo vivo cuando empieza `Activity.recreate()` en Android 8. La app solo podría evitarlo cerrando el diálogo antes de que empiece la recreación, y `onPause` es la primera llamada que recibe. La rotación real (relanzamiento del sistema) pasó en todas las ejecuciones de API 26. No se probaron otros relanzamientos del sistema, como el cambio de modo noche o de idioma, ni un teléfono API 26 físico.

Opciones para decidir (Codex o el usuario):

1. Aceptar el caso `recreate()` como defecto conocido de la plataforma en API 26, manteniéndolo visible.
2. Un rodeo en la app, por ejemplo forzar el recálculo de foco alternando `FLAG_NOT_FOCUSABLE` tras reanudar. Toca la ventana de privacidad solo para un camino que la app no usa; no se aplicó.

## Matriz final: misma pareja de APK en ambos emuladores

APK copiados en `work/claude-cl03b-final/` con `SHA256SUMS`. Bibliotecas nativas recompiladas desde la fuente actual, posterior a C06.

| Artefacto | SHA-256 |
|---|---|
| APK principal `app-debug.apk` | `3ff35f2e7c89d2a9a65708e93addf44222762400f7a80eef4cfb6ba1785bf1e9` |
| APK instrumentado `app-debug-androidTest.apk` | `0a418ac4fc94a199a86be29431f551a1779f775ac328da03175f5c5fd3b33a49` |
| `arm64-v8a/libeyrax_mobile.so` | `a710d885d66738ff85a98d8a80b4d6b990c0f9f4ce59ece2bfd62601632882bd` |
| `x86_64/libeyrax_mobile.so` | `f6cfb66cb4c592ba756b66cde80f8f8fc0c0584ca530bd69c5a665392f1f2631` |

El `base.apk` instalado en API 26 y en API 36 tiene `3ff35f2e…` en ambos.

| Emulador | Suite (controlador) | Sonda | Registros (`work/`) |
|---|---|---|---|
| API 26 `eyrax-local-8fbfd0bd810a` | 7/8. Falla `uriReviewIsDiscardedOnActivityRecreate`. | 4/5. Falla el cierre en `onPause`. | `claude-cl03b-final-api26-flow.log`, `-probe.log` |
| API 36 `eyrax-local-d90e5de3b94b` | **OK (8 tests)** | **OK (5 tests)** | `claude-cl03b-final-api36-flow.log`, `-probe.log` |

Otras corridas de API 26 con la estructura separada: `claude-cl03b-api26-flow.log` (7/8, el mismo caso). Las ejecuciones previas de la prueba combinada se conservan en `claude-cl03-api26-flow*.log`.

## Pendiente

- ~~Decidir el caso `recreate()` de API 26~~: el usuario eligió el rodeo (CL03-c).
- Prueba de muerte real del proceso con orquestación externa (`KEYCODE_HOME` + `am kill` y regreso).
- Teléfono físico (T14).
- No se extrajeron los casos de ciclo de vida a un archivo aparte: se separaron dentro de `LocalVaultFlowTest` para no tocar el resto de ayudantes.

## CL03-c: rodeo aplicado (decisión del usuario, 2026-12-11)

`MainActivity.kt` (SHA-256 `99ecf12e5d4cfb6d304f0b3cdc521a90c83885d22298cc84a69ee93be3754b2a`):

- Solo Android 8 (`SDK_INT < 28`). Un segundo después de `onResume` comprueba tres cosas: la actividad está visible, no tiene diálogos propios abiertos y sigue sin foco de ventana. Si se cumplen las tres, añade `FLAG_NOT_FOCUSABLE` y lo quita 100 ms después.
- El cambio de la marca obliga al gestor de ventanas a recalcular el foco. Poner y quitar van en marcos distintos: en el mismo marco se anularían y no llegarían al gestor de ventanas.
- La retirada se ejecuta siempre, incluso tras `onPause`, para que la ventana nunca quede sin poder recibir foco.
- `onPause` cancela cualquier reparación pendiente.
- Si otra ventana tiene el foco legítimamente (cortina de notificaciones, diálogo del sistema), el recálculo se lo deja.
- `FLAG_SECURE`, el cierre de diálogos en `onPause`, la limpieza de campos e `isSaveEnabled=false` siguen igual.

La sonda y las pruebas no cambian: `FocusProbeTest` `bb676fbd…`, `LocalVaultFlowTest` `77e4c1a7…`. La sonda usa diálogos genéricos fuera de la lista de la app, así que también comprueba el rodeo fuera del diálogo de EYRAX.

### Matriz final: misma pareja en ambos emuladores

Copias y `SHA256SUMS` en `work/claude-cl03c-final/`:

| Artefacto | SHA-256 |
|---|---|
| Principal `app-debug.apk` | `4508857fdc13f7e151894231ff7f205ad3b1b6f98c975982d85d2e64be6676f9` |
| Instrumentado `app-debug-androidTest.apk` | `0a418ac4fc94a199a86be29431f551a1779f775ac328da03175f5c5fd3b33a49` |
| `arm64-v8a/libeyrax_mobile.so` | `a710d885d66738ff85a98d8a80b4d6b990c0f9f4ce59ece2bfd62601632882bd` |
| `x86_64/libeyrax_mobile.so` | `f6cfb66cb4c592ba756b66cde80f8f8fc0c0584ca530bd69c5a665392f1f2631` |

Las bibliotecas se compilaron desde la fuente actual, posterior a C06/C07. Sus hashes coinciden con los de CL03-b: C07 solo tocó pruebas Rust.

| Emulador | Suite | Sonda, 3 rondas | `base.apk` instalado | Registros (`work/`) |
|---|---|---|---|---|
| API 26 | **OK (8 tests)** | **OK (5 tests)** ×3 | `4508857f…` | `claude-cl03c-api26-flow.log`, `-probe1..3.log` |
| API 36 | **OK (8 tests)** | **OK (5 tests)** ×3 | `4508857f…` | `claude-cl03c-api36-flow.log`, `-probe1..3.log` |

Antes del rodeo, en API 26, el diálogo genérico cerrado en `onPause` pasaba 1/5 y la suite iba 7/8. Después, 3/3 rondas de la sonda y 8/8 en la suite.

### Límites

- Es una carrera: 3 rondas por emulador reducen el riesgo de un acierto casual, pero no prueban su ausencia.
- Sin probar en un teléfono físico con Android 8 ni en API 27.
- Sin probar con otros relanzamientos del sistema (modo noche, idioma).
- La muerte real del proceso sigue pendiente, como prueba aparte con orquestación externa.
