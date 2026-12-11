# Primera aplicación Android local — 21 de noviembre de 2026

## Entregable

`outputs/EYRAX-Android-local-v0.1.0-debug.apk`, relativo a la carpeta principal de trabajo. SHA256: `FB8AD2A32D67871BC607B0D84F3571444F04CC1A5EE37D74A31685673450E225`.

Aplicación Kotlin nativa para Android 8/API 26 en adelante, con bibliotecas ARM64 y x86_64. Probada en un emulador AOSP Android 16 x86_64 aislado, con WHPX y datos ficticios. ARM64 está compilado y empaquetado, pero no se probó en un teléfono. El APK tiene firma de depuración; no es una publicación de producción ni la beta completa.

## Comportamiento implementado

- Crear una bóveda vacía con frase repetida; abrir copias internas y listar metadatos.
- Añadir una entrada, seleccionar cuenta, consultar contraseña enmascarada y mostrarla solo por acción explícita.
- Generar propuestas con tres referencias, longitud y símbolos tomados de las reglas de la entrada. Descartar conserva la contraseña; confirmar exige marcar que el cambio se realizó.
- Guardar una copia en un nombre nuevo, conservando archivos anteriores. Bloquear con cambios exige confirmar su descarte.
- Ocultar vistas y limpiar campos al pasar a segundo plano; usar la suspensión cifrada del núcleo y pedir la frase para reanudar. La sesión nativa pertenece al proceso, de modo que recrear la Activity no la sustituye.
- Ejecutar operaciones nativas en un trabajador único; descartar respuestas de vistas antiguas y limpiar buffers de salida. Consultar estado no renueva actividad. Un temporizador consulta el vencimiento mientras la pantalla está visible.
- Carpeta privada `noBackupFilesDir`, sin permisos de Internet ni almacenamiento externo. Backups automáticos y transferencia de datos deshabilitados mediante manifiesto/reglas. Pantalla y diálogos de secretos llevan FLAG_SECURE; los campos no entran en estado de vistas guardado ni autofill.

Las consultas nuevas `is_open` e `is_protected` del puente Rust permiten diferenciar estados sin revelar credenciales. No se cambió el formato cifrado.

## Evidencia actual

| Comprobación | Resultado y registro |
| --- | --- |
| Compilación mediante script entregado | PASS: `work/android-app-delivery-build.log` |
| Rust móvil | 3 pruebas pasadas: `work/android-app-rust-tests.log` |
| Kotlin/JNA con DLL real | 2 pruebas pasadas en JVM Windows; incluidas en el build de entrega, con JNA 5.19.1 |
| Android Lint | `No issues found.` en `work/android-gradle-build/app/reports/lint-results-debug.txt` |
| Recorrido gráfico Android | 1 prueba instrumentada completa pasada en 20,401 s: `work/android-emulator-flow.log` y `work/android-emulator-script-result.log` |
| Firma y ZIP | PASS: `work/android-apk-signature.log`, `work/android-apk-alignment.log` |
| Permisos empaquetados | Ningún permiso solicitado: `work/android-apk-permissions.log` |
| Las cuatro bibliotecas incluidas | ELF con segmentos LOAD de al menos 16 KB: `work/android-apk-native-review.json` |
| Clippy del workspace | Todos los targets/features con `-D warnings`, PASS: `work/android-app-clippy.log` |
| Resumen del APK exacto | `work/android-app-verification-summary.json` |
| Limpieza | Emulador/QEMU y ADB aislado detenidos: `work/android-emulator-cleanup.json` |
| Graphify local, sin proveedor externo | 2045 nodos, 4282 relaciones y 125 comunidades |

Las rutas `work/` son relativas a la carpeta principal de trabajo. El APK entregado se comparó por SHA256 con el archivo instalado por el script de prueba. El servidor ADB usó un puerto propio; se verificaron nombre del AVD y arranque antes de instalar. No se tocó un teléfono personal.

La prueba `LocalVaultFlowTest` ejerce la interfaz y el Rust real, sin sustituir el motor: ruta inválida, creación, alta, máscara, descarte, aprobación con casilla, guardado cifrado, protección/código incorrecto/reanudación, recreación de pantalla, reapertura y consulta del valor confirmado. Comprueba FLAG_SECURE tanto en la Activity como en los diálogos de contraseña y propuesta, y ausencia de estado guardado para campos secretos. No demuestra un cambio real en un sitio externo. El recorrido Android de segundo plano se hizo después de guardar; la conservación de cambios todavía sin guardar tiene pruebas Rust/JVM, y queda ampliar esa comprobación gráfica específica.

## Decisiones de interfaz revisadas

| Before | After | Why |
| --- | --- | --- |
| Sin aplicación móvil | Controles Android nativos, etiquetas visibles y objetivos de 48 dp | Probar interacción real sin otra capa web |
| Atributo visual API 27 en tema base API 26 | Tema cualificado `values-v27` | Conservar compatibilidad declarada sin suprimir la comprobación |
| Errores generados con prefijos o mensajes vacíos | Mensajes localizados y razón legible del núcleo | Dar una salida útil tras un fallo |
| Ventanas privadas sin regla explícita por diálogo | FLAG_SECURE en cada diálogo y prueba instrumentada | Mantener la protección al consultar o previsualizar |

## Reproducción

`apps/android/build-local-apk-windows.ps1` recibe WorkDirectory, JavaDirectory, AndroidSdk y un Destination nuevo. Genera enlaces, compila ambas bibliotecas, construye app y test APK, ejecuta Lint/pruebas JVM, verifica firma/alineación/ausencia de Internet y copia el APK sin sobrescribir. Java/Gradle/SDK/temporales se seleccionan para ese proceso y se restauran al terminar. Las dependencias tienen versiones fijadas y bloqueo estricto.

`apps/android/test-emulator-windows.ps1` requiere el archivo de una sesión EYRAX arrancada y un ADB aislado. Verifica identidad/arranque antes de instalar los APK y exige exactamente una prueba aprobada. El AVD de esta ejecución quedó detenido: su JSON histórico no demuestra que siga vivo ni autoriza reutilizar otro dispositivo.

## Límites que siguen abiertos

Esta entrega es el cliente local inicial. Las copias quedan dentro de la aplicación; exportación/importación Android, USB, recuperación independiente, organización/edición, auditoría, TOTP, sincronización, compartición y passkeys todavía no están conectados a esta interfaz. Las capacidades del escritorio/servidor no se atribuyen automáticamente a Android.

**Al pasar a otra aplicación se descarta una propuesta pendiente**, porque la suspensión actual del núcleo la cancela. La interfaz lo indica y pide usar solo datos ficticios. Falta implementar la conservación protegida y revisión de propuestas entre aplicaciones antes de usar ese flujo para cambiar credenciales reales. La confirmación probada aquí es una simulación en primer plano.

Faltan teléfono ARM64, Android API 26 real, kernel de páginas de 16 KB, cinco minutos físicos de inactividad, interrupción del proceso y pruebas de accesibilidad manual. Alineación correcta no acredita por sí sola todos esos entornos. Kotlin/JNA/IME pueden conservar copias gestionadas; no se garantiza borrado físico de memoria ni protección frente a un sistema comprometido. No hay auditoría externa completa ni credenciales reales en estas pruebas. La beta general permanece activa.
