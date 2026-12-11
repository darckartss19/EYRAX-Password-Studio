# Puente móvil inicial — 21 de noviembre de 2026

## Entrega real

`crates/mobile` es un nuevo miembro del workspace. Su objeto UniFFI `MobileVault` delega en Session y usa el formato y cifrado existentes. El código propio conserva `forbid(unsafe_code)`. Ofrece archivos con nombres limitados, metadatos sin contraseña, alta, revelación explícita, tres referencias, aprobación manual, guardado sin sobrescribir, bloqueo, suspensión cifrada y reanudación.

Kotlin generado: `apps/android/generated/studio/eyrax/core/eyrax_mobile.kt`. Script reproducible en Windows: `apps/android/generate-bindings.ps1`. Configuración: `crates/mobile/uniffi.toml`. UniFFI 0.32.2 está fijado; el generador solo se habilita con la característica `bindgen`. Se comprobó que `uniffi_bindgen` y Clap no aparecen en el grafo normal de dependencias de la biblioteca (`work/mobile-runtime-dependencies.log`). El grafo de dependencias incluye las bibliotecas del núcleo existente; no se ha medido el tamaño de un futuro APK.

SHA256 del Kotlin generado actual: `60F997159116591284D9F83C3BC168FF846BECFFC823E949DC05C72F2B5C6030`.

## Pruebas efectivamente ejecutadas

- Prueba inicial de API ausente: `work/mobile-red.log`.
- **3 pruebas Rust pasadas**: una unitaria y dos de integración, en `work/mobile-all-tests.log`. Comprueban creación/reapertura, rechazo de frase incorrecta, formato cifrado, lectura del archivo móvil desde Session de escritorio, metadatos sin contraseña, propuestas sin cambio hasta confirmar, descarte, no sobrescritura, rutas inválidas y protección/reanudación con cambios pendientes.
- Comprobación de inactividad escrita primero con fallo observable: `work/mobile-idle-red.log`. El caso pasó después de añadir el control del plazo al puente. Adelanta la actividad mediante un instante de prueba; no representa cinco minutos físicos en Android.
- **2 pruebas FFI pasadas**: `crates/mobile/tests/test_ffi.py`, resultado `work/mobile-ffi.log`. Python generado carga una DLL real y ejerce el contrato UniFFI sin simular el motor: ciclo cifrado, propuestas, errores, rutas, bloqueo, suspensión y reanudación. La prueba no usa Kotlin ni Android.
- Compilación y generación reproducibles: PASS, `work/mobile-generation-repro.log`. El script ejecutado usa descubrimiento de configuración por crate, `--metadata-no-deps` y `--no-format`. No se ejecutó ktlint; no está instalado.
- Clippy de todo el workspace con todos los targets/features y `-D warnings`: PASS, `work/mobile-final-clippy.log`.
- Graphify actualizado localmente sin proveedor externo: 1938 nodos, 4057 relaciones, 102 comunidades.

Las rutas `work/` son relativas a la carpeta principal de trabajo. Solo se usaron archivos y credenciales ficticios en carpetas de prueba. No se cambió el formato de bóveda ni el cifrado.

## Límites y siguiente trabajo

No había Java, Gradle, SDK ni NDK disponibles en este entorno al comprobar las herramientas. No se compiló Kotlin, no se generó un `.so` Android y no se produjo un APK. La DLL Windows es un artefacto de pruebas, no una aplicación móvil. Continúan pendientes proyecto Android, interfaz, ciclo de vida/temporizador, limpieza de vistas, integración JNA/ART, almacenamiento y selectores Android, restauración cruzada, sincronización y pruebas en emulador/dispositivo.

El código confiable de Android deberá proporcionar su carpeta privada `noBackupFilesDir` y ejecutar criptografía fuera del hilo principal. Los buffers de entrada se protegen con Zeroizing en Rust, pero el puente/JVM pueden conservar copias; no hay garantía de borrado físico de memoria. El plazo se revisa al llamar al objeto; sin temporizador ni ciclo de vida conectado aún no se garantiza la protección por el mero paso del tiempo sin operaciones. Ver [ADR 0005](adr/0005-puente-movil-rust.md).

La beta general continúa abierta; esto acredita la base móvil y sus enlaces, no un cliente Android terminado.
