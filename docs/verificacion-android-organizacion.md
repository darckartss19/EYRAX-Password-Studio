# Android 0.1.3 local — datos y organización de entradas

Entregable: `outputs/EYRAX-Android-local-v0.1.3-debug.apk`, fuera del repositorio.

SHA256: `1BA903E17DC463203C3407E98D8853E91A8BA9D83CEA4C622BD2770ACD4A5669`.

Versión 0.1.3-local, código 4, ARM64/x86_64, Android 8 o posterior y firma debug. Probado en Android 16 AOSP x86_64 emulado. Solo datos ficticios; no es la beta completa.

## Cambios

La entrada seleccionada muestra su ruta categoría › grupo › subgrupo. «Editar datos de la cuenta» permite cambiar título, usuario y sitio sin modificar la contraseña. «Mover a un grupo» asigna los tres nombres con las validaciones del motor: ningún nivel vacío, nombres de hasta 128 bytes y sin caracteres de control. El motor elimina espacios exteriores en la ubicación. Los datos de cuenta tienen su límite existente de 1024 bytes y el título no puede estar vacío. El sitio se almacena como texto, sin abrirlo ni contactar un proveedor externo.

Cada operación correcta incrementa la revisión y deja cambios sin guardar. Cancelar un formulario no llama al motor. Una validación fallida no cambia la revisión. El puente móvil rechaza edición y movimiento si hay una propuesta pendiente, para que no se pierda por otra operación. La interfaz ya restringía esas acciones durante una propuesta; se añadió el control también en la frontera Rust/Kotlin.

Los formularios precargan los valores vigentes. Guardar crea una copia nueva; respaldo y restauración conservan los datos editados y los tres niveles. Se mantienen los flujos previos de propuesta recuperable y respaldo cifrado.

## Evidencia ejecutada

Los registros indicados están en work, fuera del repositorio.

| Comprobación | Resultado | Registro |
| --- | --- | --- |
| Regresión Rust móvil, incluidos recuperación y organización | 7 aprobadas, sin omisiones | `mobile-organization-regression.log` |
| Kotlin/JVM contra Rust real | 3 aprobadas, sin omisiones | `android-organization-kotlin-results.xml` |
| Recorrido gráfico, incluidos selector real y restauración | 1 aprobada en 46,944 segundos | `android-organization-flow.log` |
| Android Lint | No issues found | `android-organization-lint-results.txt` |
| Clippy de motor/sesión/móvil con todos los targets y advertencias como errores | Aprobado | `mobile-organization-clippy.log` |
| Firma debug, ZIP alineado a 16 KB y ningún permiso solicitado | Aprobado | `android-organization-signature.log`, `android-organization-alignment.log`, `android-organization-permissions.log` |
| Cuatro bibliotecas del APK, ARM64/x86_64 | Segmentos ELF LOAD alineados al menos a 16 KB | `android-organization-native-review.json` |

La prueba Rust nueva comprueba edición, movimiento con caracteres Unicode, título/ubicación inválidos, ID inexistente, operaciones bloqueadas, rechazo ante una propuesta pendiente y persistencia tras guardar/reabrir. La contraseña se comprueba antes y después. El intento RED por métodos ausentes está en `mobile-organization-red.log`; la primera ejecución verde, en `mobile-organization-green.log`.

La prueba Kotlin amplía el respaldo real para editar y organizar antes de exportar y comprobar los cuatro datos correspondientes al restaurar. La prueba instrumentada modifica la cuenta y su ruta desde los formularios reales, comprueba que la contraseña sigue igual y que la ruta vuelve a aparecer después de restaurar el respaldo seleccionado con DocumentsUI. Mantiene las comprobaciones anteriores de aprobación, salida real al lanzador, frase incorrecta, copia cifrada y ausencia de sobrescritura. El auxiliar de pulsación desplaza los controles fuera de pantalla antes de activarlos; no sustituye las acciones del motor ni la interacción de los formularios.

Construcción reproducible: `apps/android/build-local-apk-windows.ps1`, con WorkDirectory, JavaDirectory, AndroidSdk y Destination nuevo. Registro de esta construcción: `android-organization-build.log`. La misma clase `LocalVaultFlowTest` se ejecutó en el AVD EYRAX aislado con servidor ADB 60604 y serial emulator-5566. La huella del APK instalado coincide con el entregado.

El emulador propio, su proceso QEMU y el servidor ADB quedaron detenidos: `android-organization-cleanup.json`. El mapa se actualizó localmente sin servicios externos: 2149 nodos, 4569 relaciones y 131 comunidades (`graphify-android-organization.log`, visor `graphify-out/graph.html`).

## Revisión de interfaz

| Antes | Después | Motivo |
| --- | --- | --- |
| Ubicación asignada por defecto y oculta | Ruta visible de tres niveles | Identificar la ubicación de la entrada |
| Datos fijos después del alta | Formulario con valores actuales | Corregir datos sin cambiar contraseñas |
| Sin movimiento desde Android | Tres campos para cambiar la ruta | Organizar reutilizando las reglas del motor |
| Más controles en la pantalla | Desplazamiento automático en la prueba | Verificar acciones fuera del área inicialmente visible |

## Límites

Se implementó la asignación de rutas; no una navegación por árbol ni búsqueda o filtros de grupos. Papelera, historial y cambio manual de contraseña fuera del generador tampoco están conectados a Android. Continúan pendientes auditoría, TOTP, sincronización, compartición, passkeys/autofill, accesibilidad manual, teléfono ARM64, Android API 26 físico, USB y fallos de proveedores externos. No se realizó auditoría criptográfica externa. La beta sigue incompleta y se limita a datos ficticios.
