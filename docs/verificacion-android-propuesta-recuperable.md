# Android 0.1.1 local — propuesta recuperable entre aplicaciones

Entregable: `outputs/EYRAX-Android-local-v0.1.1-debug.apk`, fuera del repositorio EYRAX.

SHA256: `7BDD3A283E3BD997C97D4490194481C5A68C3903C900978F8D5C923012854220`.

Aplicación `studio.eyrax.android`, versión `0.1.1-local`, código 2. Firma de desarrollo, Android 8 o posterior, ARM64 y x86_64. Solo datos ficticios: no es la beta completa ni una entrega de producción.

## Comportamiento implementado

La pausa de Android cifra conjuntamente la bóveda y la propuesta pendiente en memoria, mediante el [formato de sesión protegido](verificacion-propuesta-protegida.md). Al volver se exige la frase maestra. Una frase incorrecta no elimina el paquete. Reanudar no modifica la contraseña vigente.

La pantalla muestra que existe una propuesta, permite consultar la contraseña vigente y ofrece una revisión explícita de la propuesta. Esta revisión identifica título, usuario, sitio y revisión, mantiene el secreto oculto y exige marcar de nuevo la confirmación manual. Cerrar la revisión o pulsar «Mantener pendiente» conserva la propuesta; «Descartar» la elimina. No se permite editar ni guardar desde esa pantalla hasta resolver la propuesta. El bloqueo pide confirmar el descarte de cambios y propuestas.

No se usan preferencias, estado de la actividad ni archivos para guardar el secreto pendiente. Si el proceso termina, se pierde. La suspensión por inactividad del motor conserva su política anterior de descartar propuestas; la conservación nueva corresponde a la pausa explícita de la aplicación.

## Pruebas ejecutadas

| Comprobación | Resultado | Evidencia en work |
| --- | --- | --- |
| Rust móvil: 1 prueba unitaria y 3 de integración | 4 aprobadas | `mobile-pending-green.log` |
| Sesión: ciclo de vida, recuperación, organización, propuestas y otros flujos existentes | 13 aprobadas | `mobile-pending-session-regression.log` |
| Kotlin/JVM contra la DLL Rust real | 2 aprobadas, sin omisiones | `android-pending-kotlin-results.xml` |
| Recorrido gráfico Android real | 1 aprobada, 25,952 segundos | `android-pending-flow.log` |
| Android Lint | No issues found | `android-gradle-build/app/reports/lint-results-debug.txt` |
| Clippy, todos los targets de motor/sesión/móvil, advertencias como errores | Aprobado | `mobile-pending-clippy.log` |
| Firma debug, alineación ZIP de 16 KB y permisos | Aprobado; ningún permiso solicitado | `android-pending-signature.log`, `android-pending-alignment.log`, `android-pending-permissions.log` |
| Las cuatro bibliotecas dentro del APK: ELF y segmentos LOAD | Alineación mínima de 16 KB | `android-pending-native-review.json` |

El recorrido instrumentado utiliza el Rust real sobre Android 16 AOSP x86_64, en el AVD sintético propio `eyrax-local-d90e5de3b94b`. Crea una bóveda y entrada ficticias, descarta una primera propuesta y genera otra. Comprueba la propuesta oculta, la mantiene y vuelve a revisarla. Marca la confirmación y **sale mediante el botón Inicio real**; exige que la actividad quede en estado CREATED antes de volver a abrirla.

Después rechaza una frase incorrecta, reanuda con la correcta, comprueba que la contraseña vigente sigue siendo la original y que la propuesta recuperada es idéntica. La confirmación aparece otra vez desactivada hasta marcar la casilla. Solo entonces aplica, guarda una copia cifrada, protege/reanuda, recrea la actividad y reabre el archivo. También verifica rutas inválidas, ausencia de Internet y backup automático, campos sin estado guardado y FLAG_SECURE en actividad y diálogos. No se tomaron capturas del secreto.

Este flujo demuestra la salida al lanzador y el retorno. No demuestra un cambio aceptado por un sitio externo ni una prueba en un teléfono físico. Los datos seguían sin guardar durante la primera salida con propuesta.

La primera instalación del paquete de instrumentación falló por una firma debug diferente al recompilarlo fuera del entorno del constructor. Se reconstruyó con `build-local-apk-windows.ps1`, que fija el mismo entorno para ambos APK. La instalación y la ejecución posteriores pasaron. Los registros de construcción son `android-pending-build.log`, `android-pending-instrumentation-build.log` y `android-pending-build-final.log`.

## Revisión de interacción

| Antes | Después | Motivo |
| --- | --- | --- |
| Salir descartaba la propuesta | Pausa cifrada y revisión tras autenticar | Permitir volver al cambio sin alterar la contraseña vigente |
| Cerrar el diálogo descartaba implícitamente | Cerrar conserva; descartar es una acción explícita | Evitar pérdida accidental |
| Vista previa sin contexto de cuenta | Título, usuario, sitio y revisión visibles | Revisar qué entrada recibirá el cambio |
| Casilla marcada antes de salir | Revisión nueva con casilla sin marcar | Exigir una decisión explícita después de recuperar |
| Acciones de edición disponibles | Resolver primero la propuesta | Evitar que otra operación la sustituya silenciosamente |

## Reproducción y límites

Compilar con `apps/android/build-local-apk-windows.ps1`, proporcionando WorkDirectory, JavaDirectory, AndroidSdk y un Destination nuevo. El constructor genera Kotlin, ambas bibliotecas Rust y los dos APK con el mismo entorno de firma. `test-emulator-windows.ps1` ejecuta la clase instrumentada únicamente sobre una sesión EYRAX activa y verificada; su salida histórica predeterminada es `android-emulator-flow.log`. En esta ejecución se invocó la misma clase mediante ADB aislado y se conservó por separado `android-pending-flow.log`.

Se usó el servidor ADB 60602 y el emulador emulator-5562; se verificó su identidad antes de instalar y detener. El emulador, QEMU y ese servidor quedaron detenidos: `android-pending-cleanup.json`. Los archivos JSON de sesión son registros históricos, no prueba de procesos vivos.

Mapa de código actualizado localmente con backend desactivado: 2089 nodos, 4387 relaciones y 121 comunidades. Registro `graphify-android-pending.log`; visor en `graphify-out/graph.html`.

Faltan recuperación tras finalizar el proceso, teléfono ARM64, Android API 26 real, kernel con páginas de 16 KB, accesibilidad manual y cambio en un proveedor externo. Continúan pendientes funciones móviles de exportación/recuperación, organización, auditoría, TOTP, sincronización, compartición, passkeys y autofill. La alineación comprobada no acredita por sí sola todos los dispositivos. No se realizó auditoría criptográfica externa. La beta permanece incompleta.
