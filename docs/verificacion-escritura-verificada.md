# Relectura verificada antes de publicar archivos — C06, 2026-12-11

Avance parcial T04. Cambia la fuente Rust del guardado local compartido; no cambia formato, claves, cifrado, contratos o dependencias. Los APK e instaladores ya entregados son anteriores a C06 y todavía no incluyen este incremento.

## Problema y cambio
El helper write_verified_file escribía en un temporal del directorio destino, sincronizaba, ejecutaba un verificador opcional y publicaba sin sobrescribir. La copia de recuperación autentica el contenido desde ese callback, pero la escritura normal usaba un callback vacío. Faltaba una comparación común de los bytes releídos con los preparados para publicar.

Ahora, después del callback y antes de persist_noclobber, se rebobina el temporal y se releen como máximo tamaño esperado + 1 bytes. Cualquier diferencia de longitud o contenido devuelve Storage/InvalidData, no un fallo de frase maestra. El archivo definitivo no se publica por esa ruta y el temporal se libera. Los errores del verificador específico se conservan; la comprobación adicional no reemplaza la autenticación AEAD de la copia de recuperación.

La comparación utiliza bytes cifrados ya preparados por el llamador. No vuelve a derivar la clave ni cambia nonces. No es una comparación de secretos. La publicación sigue siendo sin sobrescritura y en el mismo directorio. El cliente solo marca la sesión como guardada después de que save_new termine correctamente.

## Pruebas de fallo
El módulo storage_tests, separado de lib.rs para evitar añadir otro bloque de pruebas al archivo principal, inyecta fallos mediante el callback privado ya existente. Los datos son bytes sintéticos del helper de almacenamiento, no credenciales ni una prueba nueva del algoritmo criptográfico.

1. Cambiar un byte del temporal: rechaza y no deja destino ni temporal.
2. Truncar el temporal: mismo rechazo y limpieza.
3. Añadir un byte: mismo rechazo, con relectura acotada.
4. Crear otro destino durante la verificación: AlreadyExists, conserva exactamente el archivo del otro escritor y limpia el temporal.
5. Aceptar bytes completos: destino ausente dentro de la verificación y presente solo al finalizar con contenido exacto.

Los tres primeros controles fallaron en la implementación anterior; dos controles positivos ya pasaban. Después del cambio pasaron los cinco. La clasificación final es Storage/InvalidData. La suite definitiva del workspace, con funciones por defecto, terminó con 145 pruebas aprobadas, 0 fallos y 7 omitidas por requerir arneses externos (API/PostgreSQL, navegador o conector preparado). Clippy de todo el workspace y todos los targets terminó con -D warnings y salida 0. Las cinco pruebas nuevas están incluidas en esas 145; las repeticiones anteriores no se suman.

## Comandos reproducibles
Con CARGO_HOME, RUSTUP_HOME, CARGO_TARGET_DIR y TEMP/TMP apuntando a las herramientas y directorios de work de la sesión, y MinGW en PATH:

```powershell
cargo test --locked --manifest-path outputs/EYRAX/Cargo.toml -p eyrax-vault --lib storage_tests
cargo test --locked --manifest-path outputs/EYRAX/Cargo.toml --workspace -- --test-threads=4
cargo clippy --locked --manifest-path outputs/EYRAX/Cargo.toml --workspace --all-targets -- -D warnings
```

Evidencia local fuera del repositorio: work/C06-storage-red.log, C06-storage-green.log, C06-workspace-tests.log (primera ejecución), C06-workspace-final-tests.log y C06-clippy.log. Los recuentos de repeticiones no se suman como casos distintos.

## Límites
Prueba en Windows sobre archivos temporales locales. La relectura puede satisfacerse desde la caché del sistema operativo: no demuestra resistencia a un corte eléctrico, fallo físico de disco, retirada de USB o pérdida de metadatos de directorio. No protege cambios posteriores a la comprobación frente a un atacante con el mismo acceso al proceso/disco. Los documentos Android que usan proveedores de archivos externos tienen otra frontera de escritura que debe verificarse por separado.

T04 continúa abierta: faltan fallos reales/terminación de proceso por etapas, durabilidad por plataforma, USB y revisión de seguridad independiente del producto. No hay una auditoría criptográfica nueva ni autorización implícita para almacenar credenciales reales.