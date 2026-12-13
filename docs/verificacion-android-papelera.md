# Android 0.1.6 local — papelera, restauración y eliminación de la copia actual

Entregable: `outputs/EYRAX-Android-local-v0.1.6-debug.apk`, fuera del repositorio.

SHA256: `C32A46B2189581EEE93F13BB20F943F4D154151A671FFA7D1CCBF8A1B192E097`.

Versión 0.1.6-local, código 7; firma debug, ARM64/x86_64 y minSdk declarado 26. Ejecución en Android 16 AOSP x86_64 emulado. Solo datos ficticios; no es la beta completa.

## Funciones

«Enviar a papelera» muestra la identidad de la cuenta y pide confirmación. La entrada deja de figurar en la lista activa y no puede revelarse por el puente como si siguiera activa. La papelera muestra título, usuario, sitio y ubicación para distinguir cuentas. No incluye contraseñas, historial secreto ni semillas TOTP en sus metadatos.

«Restaurar entrada» devuelve el registro completo, con el mismo ID, a su ubicación original. Limpia los filtros y selecciona la cuenta restaurada. La papelera puede guardarse, reabrirse y viajar dentro del respaldo cifrado independiente.

«Eliminar de esta copia» exige marcar una casilla y después pulsar el botón de eliminación. Atrás o Cancelar no ejecutan la operación; una revisión nueva vuelve a pedir la casilla. El puente Rust también exige confirmación y rechaza las operaciones con sesión bloqueada/suspendida, ID inválido o propuesta de contraseña pendiente.

La eliminación retira la entrada del estado actual. **No elimina los archivos anteriores ni los respaldos y no equivale a borrado físico seguro.** Todos los cambios deben conservarse mediante una copia nueva. Atrás desde la papelera vuelve a las cuentas, mientras que los diálogos conservan su cierre propio.

## Modelo y compatibilidad

`MobileSummary` incorpora una colección `MobileTrashEntry` sin secretos. Se regeneraron los enlaces Kotlin y las bibliotecas Rust para ambas arquitecturas. Se amplió también `TrashSummary` con metadatos de identidad/ubicación; el renderizador Tauri existente utiliza ID y título e ignora los campos adicionales. Se inspeccionó ese consumo, pero no se atribuye una nueva prueba gráfica de Tauri a esta entrega.

Se reutilizan las operaciones del motor sobre el registro completo; no se reconstruyen contraseñas ni TOTP desde el resumen. El formato cifrado EYRAX01 no cambió. La operación nueva `Session.purge_entry` comprueba sesión, propuesta pendiente y confirmación antes de mutar. Los errores no incrementan la revisión.

Los selectores de respaldo usan ahora `ActivityResultContracts.CreateDocument` y `OpenDocument`, disponibles mediante AndroidX Activity ya incorporado. Se retiraron las llamadas antiguas de resultados de actividad y se corrigió el nombre del parámetro de `onCreate`. Esto resuelve las advertencias de compilación encontradas; el recorrido vuelve a utilizar el selector real y verifica la escritura y la restauración.

## Pruebas ejecutadas

Registros en work, fuera del repositorio. Los intentos enfocados repetidos no se cuentan como pruebas distintas.

| Comprobación | Resultado | Evidencia |
| --- | --- | --- |
| Sesión Rust compartida | 13 aprobadas | `mobile-trash-regression.log` |
| Móvil Rust: 8 anteriores y 3 nuevas de papelera | 11 aprobadas | `mobile-trash-base-regression.log`, `mobile-trash-regression.log` |
| Kotlin/JVM contra Rust real | 4 aprobadas | `android-trash-NativeVaultTest-results.xml` |
| Kotlin/JVM de búsqueda y navegación | 2 aprobadas | `android-trash-EntryBrowserTest-results.xml` |
| Recorrido gráfico completo | 1 aprobada, 126,173 segundos | `android-trash-flow.log` |
| Clippy, motor/sesión/móvil, todos los targets y advertencias como errores | Aprobado | `mobile-trash-clippy.log` |
| Android Lint final | No issues found | `android-trash-lint-results.txt` |
| Firma debug, ZIP a 16 KB y permisos | Aprobados; sin Internet ni almacenamiento general | `android-trash-signature.log`, `android-trash-alignment.log`, `android-trash-permissions.log` |
| Bibliotecas del APK, ARM64/x86_64 | 4 ELF con segmentos LOAD alineados al menos a 16 KB | `android-trash-native-review.json` |

Las pruebas Rust nuevas comprueban conservación de contraseña vigente, historial y TOTP mediante respaldo/restauración; un segundo cliente Rust reabre el archivo y verifica el código RFC 6238 `94287082` a los 59 segundos. También prueban confirmaciones falsas, ID inexistente, doble envío, restauración de una entrada activa, sesión cerrada/suspendida y propuesta pendiente. La eliminación confirmada impide restaurar desde el estado nuevo, pero un archivo guardado anteriormente sigue conteniendo la entrada y permite recuperarla. Esto comprueba el límite real del borrado lógico.

El intento RED por métodos/campos aún ausentes se conserva en `mobile-trash-red.log`. La primera prueba verde está en `mobile-trash-green.log`; las regresiones citadas corresponden al modelo final con metadatos de identidad adicionales.

La prueba Android cancela un envío y comprueba la contraseña; envía la cuenta, guarda una copia, bloquea y reabre con la entrada aún en papelera. Verifica sus metadatos y la ausencia del botón de consulta de contraseña dentro de la papelera. Atrás vuelve a la lista activa. Restaura y comprueba contraseña y ubicación originales.

Después envía otra cuenta a la papelera, marca la casilla de eliminación y cancela con Atrás: la entrada sigue presente. Reabre, comprueba el botón deshabilitado, marca y confirma la eliminación; guarda el estado nuevo. Continúa con el selector real, respaldo, rechazo de frase incorrecta, restauración, conservación exacta de un archivo anterior y salida/reapertura con autenticación. Se mantienen las comprobaciones de FLAG_SECURE y campos secretos sin estado guardado.

## Revisión de interacción

| Antes | Después | Motivo |
| --- | --- | --- |
| Sin retirada de entradas desde Android | Confirmación antes de enviarlas a papelera | Evitar una retirada accidental |
| Sin recuperación desde esa interfaz | Restauración del registro completo y selección visible | Recuperar sin reconstruir datos ni cambiar la contraseña |
| Solo título en el resumen compartido de papelera | Usuario, sitio y ruta junto al título | Distinguir cuentas parecidas |
| Sin eliminación desde la papelera móvil | Casilla y confirmación separadas, con límite explicado | Evitar confundir borrado lógico con eliminación de respaldos |
| API antigua para resultados del selector | Contratos AndroidX de documentos | Conservar el flujo probado sin advertencias de deprecación |

## Reproducción y pendientes

`apps/android/build-local-apk-windows.ps1` genera enlaces, ambas bibliotecas y APKs, ejecuta Kotlin/Lint y verifica firma/alineación. El helper Kotlin exige cuatro pruebas nativas y dos de metadatos. Construcciones: `android-trash-build.log` y `android-trash-build-final.log`; la segunda compila las tareas Android tras modernizar los selectores. El APK instalado en la prueba final coincide con el entregado.

Se usó el emulador propio con ADB aislado 60607 y serial emulator-5572. No se probaron teléfono físico, API 26, USB ni fallos/revocación de proveedores externos. Sigue pendiente mejorar el cambio de documento seleccionado tras un error de proveedor. No se atribuye el tratamiento de esos fallos a la prueba satisfactoria del proveedor local.

Continúan pendientes interfaz de historial y cambio manual fuera del generador, auditoría, TOTP móvil, sincronización, compartición y passkeys/autofill. TOTP se conserva en los datos y se probó en Rust; esto no significa que exista aún una pantalla de autenticador Android. Faltan también accesibilidad manual y revisión criptográfica externa. La beta sigue limitada a datos ficticios.

## Cierre de la entrega recuperada

Se comprobó nuevamente el SHA-256 del APK entregado: `C32A46B2189581EEE93F13BB20F943F4D154151A671FFA7D1CCBF8A1B192E097`. Los resultados conservados registran 24 pruebas Rust, 6 Kotlin y 1 recorrido gráfico satisfactorios; esta comprobación de recuperación no constituye una nueva ejecución de esas pruebas.

El mapa local se actualizó correctamente: 2212 nodos, 4744 relaciones y 126 comunidades, según `work/graphify-android-trash.log`. Visor: `graphify-out/graph.html`. El cierre del emulador propio y de su servidor ADB aislado consta en `work/android-trash-cleanup.json`.
