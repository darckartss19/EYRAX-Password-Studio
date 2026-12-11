# Android 0.1.5 local — Atrás dentro de grupos y diálogos

Entregable: `outputs/EYRAX-Android-local-v0.1.5-debug.apk`, fuera del repositorio.

SHA256: `8D4AEF7A6933EA796FC10B2221D5DA9E66AC1C00A3787EA832CF907AF6EF55F7`.

Versión 0.1.5-local, código 6; ARM64/x86_64, minSdk declarado 26 y firma debug. Ejecución comprobada en Android 16 AOSP x86_64 emulado. Solo datos ficticios; la beta sigue incompleta.

## Comportamiento

Atrás sube exactamente un nivel dentro de categoría/grupo/subgrupo, conservando la búsqueda. En la raíz no se intercepta: se usa la salida normal del sistema. Los diálogos mantienen su cierre propio. Cerrar una propuesta no la aprueba ni la descarta; al abrirla de nuevo se exige marcar otra vez la confirmación. Solo el botón explícito de confirmar cambia la contraseña.

La aplicación usa `ComponentActivity` y `OnBackPressedCallback` de AndroidX Activity 1.13.0, con versiones fijadas en Gradle. El callback pertenece al ciclo de vida y se habilita únicamente al mostrar grupos con sesión abierta, sin propuesta pendiente y con algún nivel seleccionado. Se deshabilita al pausar; «Subir un nivel» reutiliza la misma operación. No cambia el cifrado ni el protocolo del puente móvil.

El manejo manual inicial mediante `onBackPressed` fue rechazado por Lint para target 36. Se sustituyó por el componente compatible recomendado por Android, sin suprimir la comprobación. La revisión intermedia con Activity 1.12.4 señaló que había una versión estable nueva; la entrega usa 1.13.0 y Lint limpio. Referencias: [guía de Atrás predictivo](https://developer.android.com/guide/navigation/custom-back/predictive-back-gesture) y [versiones de AndroidX Activity](https://developer.android.com/jetpack/androidx/releases/activity).

## Evidencia

Registros en work, fuera del repositorio.

| Comprobación | Resultado | Registro |
| --- | --- | --- |
| Regresión sobre APK 0.1.4 antes del arreglo | Fallo reproducido: sale de la actividad dentro del subgrupo | `android-back-red-flow.log` |
| Construcción final con bloqueo estricto, sin escribir locks | Aprobada | `android-back-strict-build.log` |
| Recorrido gráfico final | 1 prueba aprobada, 100,64 segundos | `android-back-flow.log` |
| Android Lint final | No issues found | `android-back-lint-results.txt` |
| Kotlin/JVM del núcleo durante la construcción | 3 pruebas contra Rust y 2 de metadatos aprobadas | `android-back-NativeVaultTest-results.xml`, `android-back-EntryBrowserTest-results.xml` |
| Firma debug y alineación ZIP de 16 KB | Aprobadas | `android-back-signature.log`, `android-back-alignment.log` |
| Bibliotecas nativas del APK, ARM64/x86_64 | 4 ELF con segmentos LOAD alineados al menos a 16 KB | `android-back-native-review.json` |

La prueba usa `KEYCODE_BACK` enviado por el sistema al emulador; no llama al método privado de navegación. Comprueba tres retrocesos sucesivos hasta volver a las dos entradas. En el segundo nivel abre una consulta privada, vuelve con Atrás y verifica que el grupo no cambió.

También marca la casilla de una propuesta y pulsa Atrás sin confirmar. La contraseña vigente sigue siendo la original, la propuesta sigue disponible y su nueva revisión muestra Confirmar deshabilitado. El recorrido conserva las pruebas anteriores de filtros, pausa/reanudación, edición, respaldo con selector real y restauración. Finalmente pulsa Atrás en la raíz, comprueba que la actividad deja de estar reanudada, la abre de nuevo y exige autenticación antes de consultar el secreto restaurado.

El RED real se ejecutó sobre el APK anterior con huella verificada. Su fallo `NoActivityResumedException` corresponde a la espera del nivel padre tras Atrás. Una colisión de nombres de variables al ampliar el fixture se corrigió antes de esa ejecución (`android-back-red-build.log`, `android-back-red-build-corrected.log`). El núcleo Rust no cambió y no se atribuye una nueva ejecución de toda su regresión a esta entrega.

## Permisos y dependencias

AndroidX añade el permiso interno `studio.eyrax.android.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`, de nivel signature. No es acceso general a archivos ni Internet. Se revisó el manifiesto fusionado: el proveedor de inicio es privado y el receptor de instalación de perfiles exige DUMP. La inspección del APK no encontró permisos de Internet ni almacenamiento general (`android-back-permissions.log`). Se mantienen la exclusión de backup automático y FLAG_SECURE, incluidos los diálogos comprobados por la prueba.

Las dependencias se resolvieron y bloquearon con `--write-locks` durante la actualización; después se repitió la construcción en modo estricto sin esa opción. Registros: `android-back-androidx-build.log`, `android-back-stable-build.log` y `android-back-strict-build.log`. `build-local-apk-windows.ps1` sigue siendo el constructor habitual; la entrega final se verificó con las mismas tareas Gradle, firma y alineación después del cambio de dependencia.

El emulador propio, QEMU y el servidor ADB 60606 quedaron detenidos: `android-back-cleanup.json`. Mapa actualizado localmente sin servicios externos: 2176 nodos, 4627 relaciones y 119 comunidades; `graphify-android-back.log` y `graphify-out/graph.html`.

## Revisión de interacción

| Antes | Después | Motivo |
| --- | --- | --- |
| Atrás salía desde un subgrupo | Sube un nivel y mantiene la consulta | Conservar el contexto de navegación |
| Solo el botón en pantalla permitía subir | Atrás y Subir usan la misma operación | Mantener acciones coherentes |
| Ruta manual con API retirada para gestos modernos | Callback AndroidX ligado al ciclo de vida | Integrar versiones del sistema sin desactivar Lint |
| Cierre de propuesta sin prueba de casilla marcada | Caso real marcado → Atrás → revisión nueva | Verificar que cerrar no equivale a aprobar |

## Límites

No se probaron teléfono físico, Android API 26 ni gestos predictivos completos o cancelados con animación; el test verifica el evento Atrás confirmado en Android 16. Continúan pendientes papelera, historial, cambio manual fuera del generador, auditoría, TOTP, sincronización, compartición y passkeys/autofill móviles, además de accesibilidad y pruebas físicas/USB. No se realizó auditoría criptográfica externa. Solo datos ficticios.
