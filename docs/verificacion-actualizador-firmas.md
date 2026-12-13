# Verificación de paquetes con Tauri

6 de diciembre de 2026. Incremento de backend; no activa actualizaciones automáticas.

El incremento posterior de [descarga limitada GitLab](verificacion-descarga-gitlab.md) reutiliza este verificador. Los resultados que siguen corresponden al primer incremento; el informe de descarga registra las comprobaciones posteriores.

## Implementación

La función `signed_updates::verify_cached_release`, disponible con la característica opcional `signed-updates`, utiliza `tauri-plugin-updater =2.14.1`. No registra comandos IPC, no descarga, no instala y no modifica la bóveda. El ejecutable normal no registra el complemento ni contiene una clave o token de publicación.

El llamador de confianza aporta el constructor con la clave pública configurada. Se limita el manifiesto a 64 KiB y el artefacto a 512 MiB. Se acepta únicamente una versión posterior, un destino Windows y una URL de paquete del proyecto 89878601, bajo `https://gitlab.com/api/v4/projects/89878601/packages/generic/eyrax-desktop/VERSION/ARCHIVO.exe`. Se rechazan otro proyecto, dominio, esquema, puerto, credenciales en URL, consultas, fragmentos, separadores codificados y versiones de ruta diferentes.

`restore_update` y `verify` del complemento comprueban la firma minisign y vinculan la versión anunciada con el comentario firmado. Los metadatos no pueden sustituir la clave pública. La configuración HTTP limita HTTPS, desactiva proxy automático y redirecciones; este incremento solo ejercita la verificación sin conexión, por lo que no valida todavía el transporte privado ni su autenticación.

Las muestras públicas de firma y clave proceden de las pruebas de [Tauri 2.14.1](https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/updater), bajo MIT/Apache-2.0. Firman literalmente los cuatro bytes `test`; no son un instalador ni una clave de producción.

## Comprobaciones

Comando reproducible desde el repositorio: `cargo test --manifest-path apps/tauri/src-tauri/Cargo.toml --features signed-updates --locked`.

La primera ejecución falló en la preparación de las cinco pruebas: faltaba el objeto de configuración del complemento en MockRuntime. Se añadió únicamente a ese contexto de pruebas, sin activar el complemento en la aplicación normal. Evidencia inicial: `work/updater-tests-red.log` del espacio de trabajo.

La repetición final pasó cinco pruebas del verificador y las 26 existentes del escritorio, sin fallos ni omisiones. Incluye firma válida, bytes alterados, comentario firmado manipulado, versión falseada, clave ajena aunque los metadatos intenten reemplazarla, plataforma distinta, versión antigua, firma inválida, JSON incorrecto, manifiesto sobredimensionado, contenido vacío y once variantes de URL rechazadas. Registro: `work/updater-tests-final.log`.

Clippy de todos los targets con la característica activa y `-D warnings`: salida 0, 50,31 s (`work/updater-clippy.log`). El árbol de dependencias normal no incluye `tauri-plugin-updater` (`work/updater-default-tree.log`). El mapa Graphify se regeneró localmente con `--code-only` y sin backend externo: 2516 nodos, 5491 relaciones y 146 comunidades. Mantiene avisos de extractor SQL ausente y diferencia de versión entre guía y herramienta; no representa una extracción semántica completa de los documentos.

La resolución del nuevo complemento actualizó el lockfile de Tauri: Tauri 2.12.7 a 2.13.0, tauri-build 2.7.6 a 2.8.0 y dependencias compatibles. Estas versiones requieren comprobar también las 26 pruebas existentes del escritorio. La compilación GNU de pruebas emite el aviso conocido de fusión de manifiestos Windows; no se ha generado un nuevo paquete distribuible en este incremento.

Auditoría del lockfile con cargo-audit 0.23.0 y la base local consultada: cero vulnerabilidades conocidas y un aviso `chrono` sin mantenimiento. Sin errores en stderr. Esto no equivale a una auditoría criptográfica independiente.

## Pendiente para habilitarlo

Instalador NSIS/MSI firmado con versión vinculada a la firma; custodia de la clave privada fuera del repositorio; clave pública de producción; publicación de paquetes y manifiesto GitLab; acceso privado sin token compartido incrustado; pruebas de descarga, redirecciones, cancelación, límites durante descarga e instalación/reinicio preservando la bóveda. La verificación de bytes suministrados no inspecciona el formato del instalador, ni acredita quién descargó los bytes, ni resuelve esos pasos.
