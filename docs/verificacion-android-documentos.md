# Android: cambiar un documento que no está disponible

## Cambio

La interfaz permite cambiar o descartar el destino de un respaldo y el archivo elegido para restaurar. Estas acciones modifican únicamente la selección en memoria: no borran archivos, no escriben automáticamente y no cambian las credenciales. Tras un fallo de exportación se conserva la protección de sesión y se exige reanudar con la frase maestra antes de acceder a las acciones de la bóveda.

Los controles usan los mismos botones de 48 dp, etiquetas completas y separación de 8 dp que el resto de la aplicación. No se añaden animaciones ni dependencias. El mensaje distingue descartar una selección de borrar un documento y advierte que un proveedor puede haber dejado un archivo incompleto.

| Antes | Después | Motivo |
| --- | --- | --- |
| Un documento que falla queda seleccionado sin alternativa visible | Cambiar o descartar la selección | Poder continuar sin reiniciar ni abandonar la bóveda |
| Solo reintentar la misma lectura | Elegir otro respaldo mediante el selector del sistema | Recuperar desde otra copia disponible |
| No se explica el efecto de descartar un destino | Mensaje explícito de que no se borran documentos | Evitar confundir selección con eliminación de datos |

## Alcance de las pruebas

El proveedor sintético `UnavailableDocumentProvider` se incluye exclusivamente en el APK de pruebas. Rechaza las aperturas, no consulta archivos y no acepta datos. Su acceso exige el permiso de firma interno de la aplicación. La prueba asigna su URI mediante reflexión en el proceso de instrumentación; no se añade ningún punto de acceso de pruebas a la aplicación distribuida.

Se comprueban lectura y escritura fallidas, conservación exacta de archivos privados, protección y reautenticación, descarte, cancelación del selector y cambio a un documento del proveedor real para completar respaldo y recuperación. No representa una prueba de USB físico, un proveedor en la nube o una interrupción de energía.

## Estado de verificación

Se conservan dos intentos iniciales no válidos como regresión: el proveedor Kotlin en el APK de instrumentación no encontraba su biblioteca en el proceso separado (`android-document-retry-red-flow.log`, `android-document-retry-red-diagnostic.log`, diagnóstico en `android-document-retry-fixture-error.log`). Se sustituyó por un proveedor Java que solo usa Android/JDK. La primera compilación Java exigió registrar `androidJdkImage` como configuración vacía en el archivo de bloqueo; no cambiaron versiones de dependencias.

La regresión correcta está en `android-document-retry-red-confirmed.log`: la aplicación anterior rechaza la escritura, se protege y permite reautenticación, pero no presenta «Descartar destino del respaldo». El recorrido de la versión corregida pasó: `OK (1 test)`, 153,13 segundos, estado de caso 0, en `android-document-retry-green-flow.log`. La comprobación posterior del comando envolvente tuvo un error de argumentos de PowerShell; se revalidaron explícitamente los marcadores de éxito del mismo registro, sin atribuir a esa lectura una nueva ejecución de pruebas.



## Entrega y resultados finales

APK `outputs/EYRAX-Android-local-v0.1.7-debug.apk`, versión `0.1.7-local`, código 8. SHA-256: `BA77D67B11C665C36FE7599FDD97CA9F29AE5D79B0954CBC2F30611AF661994E`. Se extrajo el APK instalado en el emulador y se comprobó su coincidencia SHA-256 con la compilación antes de entregar esa misma copia. Resumen: `work/android-document-retry-verification-summary.json`.

| Comprobación | Resultado | Evidencia en `work/` |
| --- | --- | --- |
| Compilación y análisis con bloqueo estricto | PASS; Lint sin incidencias | `android-document-retry-strict-build.log`, `android-document-retry-lint-results.txt` |
| Recorrido gráfico completo | 1 aprobado, 153,13 s | `android-document-retry-green-flow.log` |
| Firma de depuración y alineación de 16 KiB | PASS | `android-document-retry-signature.log`, `android-document-retry-alignment.log` |
| Permisos del APK principal | Sin Internet ni acceso general al almacenamiento; permiso interno de firma | `android-document-retry-permissions.log` |
| Proveedor de fallos en APK distribuido | Ausente | `android-document-retry-manifest.log` |
| Cuatro bibliotecas nativas empaquetadas | SHA-256 idénticos a 0.1.6 | `android-document-retry-native-review.json`, `verify-android-document-native.py` |

Las pruebas Rust/Kotlin de 0.1.6 no se volvieron a ejecutar: no cambió el código nativo ni el módulo Kotlin core y las bibliotecas empaquetadas coinciden. No se midió cobertura de código en este cambio. La prueba gráfica conserva las comprobaciones de creación, grupos, búsqueda, propuesta pendiente, aprobación manual, papelera, persistencia, privacidad de campos/ventanas y salida con Atrás, además de los casos nuevos de documentos.

Para reproducir la compilación completa se conserva `apps/android/build-local-apk-windows.ps1`; para ejecutar la prueba se conserva `apps/android/test-emulator-windows.ps1`, que exige una sesión de emulador EYRAX propia y un servidor ADB aislado. El test requiere el APK de pruebas, que declara su proveedor; no basta instalar solo el APK principal. No deben reutilizarse los metadatos de una sesión ya cerrada.

Quedan pendientes los fallos a mitad de escritura, revocación de permisos durante una operación, interrupción de energía, proveedores de nube, USB y teléfono físico. Este proveedor solo rechaza la apertura. Continúan pendientes las demás funciones móviles y la revisión criptográfica externa. La beta no está completa y solo admite datos ficticios.

Mapa local actualizado: 2235 nodos, 4784 relaciones y 132 comunidades (`work/graphify-android-document-retry.log`). Visor: `graphify-out/graph.html`. Emulador propio y servidor ADB aislado 60617 cerrados; evidencia en `work/android-document-retry-cleanup.json`.

