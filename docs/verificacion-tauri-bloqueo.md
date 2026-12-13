# Bloqueo por inactividad · 2026-11-18

Implementación en solitario con Ponytail, ECC (search-first, TDD y verification-loop), seguridad, UI/UX Pro Max, Emil y Graphify. Prototipo para datos ficticios; no completa la beta.

## Comportamiento implementado

Tras aproximadamente cinco minutos sin interacción, la sesión Rust genera un snapshot cifrado usando el formato existente, con nonce nuevo, y libera la bóveda abierta, su clave y la propuesta pendiente. Conserva únicamente el snapshot cifrado y el indicador de cambios sin guardar. La frase maestra no se conserva. No escribe un archivo automáticamente.

Un hilo nativo comprueba el plazo cada segundo. El handler también comprueba el plazo antes de aceptar comandos; actividad o consultas posteriores no desbloquean una sesión vencida. Las consultas periódicas de estado no renuevan el plazo. La interfaz comunica eventos de interacción confiables con frecuencia limitada; al detectar suspensión cierra diálogos, limpia inputs y lista, y pide la frase maestra.

Reanudar autentica el snapshot antes de adoptar la bóveda. La frase incorrecta conserva la suspensión; la correcta recupera también los cambios pendientes. Crear, abrir, restaurar o importar otra bóveda no sustituye una sesión suspendida. Descartar exige confirmación. Cerrar con cambios, incluso suspendidos, conserva la pregunta nativa de descarte. La conservación es solo en memoria: cerrar o perder el proceso pierde cualquier cambio no guardado en archivo.

## Verificación realizada

| Prueba | Resultado observado |
| --- | --- |
| Nueva prueba de sesión antes de implementar | Falló por métodos de suspensión/actividad inexistentes |
| Suite `cargo test --locked --workspace` desde EYRAX | 53 pasadas, 0 fallidas, 1 omitida por necesitar ASP.NET Core y PostgreSQL |
| Nueva prueba de suspensión | Límites 299/300 segundos con `Instant` controlado; revelación bloqueada; frase incorrecta rechazada; cambios recuperados; propuesta descartada; descarte explícito |
| Nueva prueba de snapshots | Cifrados distintos con el mismo contenido; contraseña ausente como bytes; autenticación, clave incorrecta, alteración y exceso de tamaño |
| Suite Tauri con MockRuntime | 9 pasadas; incluye vencimiento antes de revelar, actividad incapaz de reabrir y reanudación con frase correcta |
| Prueba de peticiones sin parámetros después de añadir State/Activity | Pasó; rechaza campos extra como rutas y contraseñas |
| Formato y Clippy del workspace con todos los targets/features, `-D warnings` | Pasaron; repetidos tras añadir la prueba de snapshot |
| Formato y Clippy de Tauri con todos los targets, `-D warnings` | Pasaron; el cambio posterior solo amplió la lista del test de campos extra, que volvió a pasar |
| Renderer Edge con IPC simulado y `node --check` | Pasaron. Una aserción inicial detectó texto de bóveda vacía al bloquear; se corrigió para limpiar completamente la lista. Prueba cierre de secreto, limpieza, foco, ocultación de crear, error y reanudación |
| Compilación nativa GNU | Pasó; persiste advertencia `.rsrc merge failure: multiple non-default manifests` |
| ZIP extraído en carpeta temporal nueva | Arrancó con título `EYRAX Password Studio · Pruebas`; cierre normal solicitado |
| Graphify local `--update --code-only`, backend none | 1045 nodos, 1979 relaciones, 57 comunidades |

La suite del workspace incluye 10 pruebas de sesión, 14 de biblioteca, 1 del CLI sync, 16 de bóveda local, 5 de sync envelope, 2 de sync HTTP y 5 de TOTP. La prueba omitida no se presenta como aprobada. No se midió cobertura ni se ejecutó una auditoría externa de seguridad o dependencias nueva.

## Entrega

ZIP: `../../EYRAX-tauri-bloqueo-gnu-windows-x64.zip`. Extraer los tres archivos juntos y abrir `EYRAX-Tauri.exe`.

SHA-256: `A35D1C99C2632C04087DCCF91F09110A3C3DA0BD771F477AFA925FD13C0BEB57`.

## Límites pendientes

- Los tests controlan el tiempo del puente o simulan el estado en Edge. No se comprobó esperar cinco minutos en WebView2 real. La prueba de arranque solo demuestra proceso y ventana.
- Un selector u operación nativa que mantiene el mutex retrasa la suspensión hasta que termina. La comprobación periódica reintenta si el mutex está ocupado; errores de cifrado no se convierten en un descarte silencioso.
- La limpieza visual depende del renderizador y su consulta periódica; no hay garantía de borrado de copias administradas en WebView ni defensa contra malware o volcados de memoria.
- Falta integrar bloqueo/suspensión de Windows. Las copias compartidas abiertas sin bóveda todavía no tienen temporizador. Falta MSVC y validación de cambios pendientes al cerrar la ventana real.
- Graphify omite documentos/imágenes por code-only y SQL por falta de `tree_sitter_sql`.

El objetivo completo continúa: sincronización e invitaciones en Tauri, Android, passkeys, extensión Opera/GX, identidad de producción y pruebas en dispositivos reales permanecen abiertos.
