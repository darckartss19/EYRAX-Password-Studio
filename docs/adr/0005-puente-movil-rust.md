# ADR 0005 — Android reutiliza el núcleo Rust mediante UniFFI

Estado: aceptado para el desarrollo del prototipo; integración Android pendiente de validar.

## Decisión

El nuevo crate `crates/mobile` expone un objeto `MobileVault` mediante UniFFI de Mozilla 0.32.2, fijado en Cargo.lock. Delega en `eyrax-desktop-session` y conserva el formato cifrado existente. No introduce otro cifrado ni una segunda implementación de Argon2/XChaCha en Kotlin. El código propio mantiene `forbid(unsafe_code)`; los enlaces y su transporte son generados por UniFFI. La herramienta de generación es una característica opcional, separada de la compilación normal de la biblioteca.

Kotlin recibirá metadatos separados de secretos. Crear/abrir/reanudar y añadir contraseñas usan buffers de bytes, protegidos con Zeroizing al entrar en Rust. Revelar o previsualizar es una acción explícita que devuelve bytes. Confirmar o descartar sigue pasando por la misma revisión de Session. No se prometen borrados físicos de las copias gestionadas por UniFFI/JNA/JVM.

El constructor recibe únicamente la carpeta privada proporcionada por el código confiable de Android, preferentemente `Context.noBackupFilesDir`. Los métodos de archivo aceptan un nombre simple `.eyrax`, sin rutas, y rechazan enlaces simbólicos existentes. El constructor no demuestra por sí mismo que una carpeta pertenezca a la aplicación: esa frontera corresponde al adaptador Android. La exclusión de rutas no constituye aislamiento frente a un atacante que ya controle el proceso o la carpeta privada.

El puente ofrece suspensión cifrada con cambios pendientes y reanudación autenticada. Comprueba el plazo de cinco minutos antes de sus operaciones; las consultas de metadatos no renuevan actividad. El futuro cliente debe conectar el ciclo de vida y su temporizador, limpiar sus vistas al bloquear y ejecutar las operaciones costosas fuera del hilo principal. Comprobar un plazo al llamar al puente no reemplaza ese temporizador.

## Consecuencias y prueba disponible

Hay pruebas Rust y una integración real con la DLL a través de enlaces Python generados, además del enlace Kotlin generado. Estas pruebas se ejecutan en Windows; no prueban ART, JNA en Android, NDK, APK, proveedor biométrico, passkeys, almacenamiento SAF ni un dispositivo físico. Esas verificaciones siguen pendientes.

Referencias consultadas: [UniFFI](https://github.com/mozilla/uniffi-rs), [macros](https://mozilla.github.io/uniffi-rs/next/proc_macro/index.html), [configuración Kotlin](https://mozilla.github.io/uniffi-rs/next/kotlin/configuration.html), [Gradle/JNA](https://mozilla.github.io/uniffi-rs/next/kotlin/gradle.html). El CLI 0.32.2 reconoce el archivo `uniffi.toml` por crate desde el workspace; su opción `--config` espera un formato global distinto. El script usa descubrimiento por crate y metadata sin dependencias, pues la API exportada solo contiene tipos propios y primitivos.
