# Copia remota de conflicto en Tauri · 2026-11-19

Incremento realizado en solitario con Ponytail, ECC, seguridad, UI/UX Pro Max, Emil y Graphify. Es recuperación separada para revisar conflictos; no los fusiona ni resuelve automáticamente.

## Implementación

Guardar copia remota reutiliza el cliente HTTPS y el paquete cifrado del dispositivo. Exige una bóveda abierta con checkpoint y un UUID remoto coincidente. Descarga revisiones posteriores al checkpoint y guarda el último snapshot verificado de las páginas recogidas en otro archivo, usando la frase maestra local existente.

El método del puente recibe `&self`: no adopta datos, cambia el checkpoint local, elimina propuestas ni descarta cambios pendientes. Puede usarse con cambios sin guardar. Conserva entradas, revisión e indicador dirty; no escribe sobre destinos existentes. Si no hay revisiones posteriores, no crea archivo. Las claves se descifran y usan dentro de Rust.

Summary añade únicamente el indicador booleano has_sync_checkpoint para habilitar la acción. El handler también valida el requisito antes de abrir selectores. La respuesta de copia no incluye un Summary remoto, evitando que el renderer la adopte por el flujo normal de descarga. El formulario distingue la operación de Descargar cambios y Enviar copia; token/código se limpian al enviar o cerrar.

Si quedan páginas, el resultado advierte que la copia es parcial. La bóveda original conserva su checkpoint: repetir desde ella empieza otra vez en el mismo punto. Para revisar o continuar desde el checkpoint de la copia hay que guardar primero el trabajo local y abrir después el archivo remoto. No hay comparación ni fusión gráfica todavía.

## Verificación realizada

| Comprobación | Resultado observado |
| --- | --- |
| Nueva prueba antes de implementar | Falló por método/tipo de error inexistentes |
| Prueba de requisito previo | Pasó: sesión bloqueada o sin checkpoint rechazada antes de acceder al paquete o a red |
| Prueba TLS ampliada | Pasó: primera descarga autenticada, checkpoint local, cambios locales pendientes y recuperación de revisión remota 2 en archivo distinto. La copia se reabre con la frase local, tiene título remoto posterior y excluye la entrada local nueva |
| Ausencia de novedades y errores | No crea archivo con página vacía; HTTP 401 y JSON inválido conservan sesión; destino existente permanece intacto; Summary local antes/después idéntico con dirty=true |
| `cargo test --locked -p eyrax-desktop-session sync:: -- --test-threads=1` | 8 pruebas pasadas; incluye descarga, envío idempotente, dispositivos y paquetes |
| Suite Tauri MockRuntime | 14 pasadas; destino inyectado rechazado, falta de checkpoint detectada antes de selectores, lista local intacta |
| Renderer Edge con IPC simulado | Pasó: deshabilitado sin checkpoint, habilitado tras descarga, copia permitida con dirty=true, descarga normal bloqueada con dirty=true, cancelación/error, limpieza de token/código, copia parcial y ausencia de archivo; Summary local idéntico |
| `node --check apps/tauri/ui/app.js` | Pasó |
| Clippy workspace todos los targets/features con `-D warnings` | Pasó |
| Clippy Tauri todos los targets con `-D warnings` | Pasó |
| Formato Rust | Ejecutado en ambos manifiestos |
| Compilación GNU | Pasó con advertencia conocida `.rsrc merge failure: multiple non-default manifests` |
| Features de producción Tauri | No habilita sync-local-test |
| Graphify local code-only, backend none | 1108 nodos, 2111 relaciones, 60 comunidades |

Son 22 pruebas Rust distintas: las comprobaciones específicas están incluidas en las 8 del módulo y no se suman otra vez. La suite completa del workspace y ASP.NET/PostgreSQL no se repitieron. No se midió cobertura ni se hizo una auditoría externa nueva. Las pruebas TLS usan transporte real local y datos sintéticos; el renderer usa IPC simulado.

El ZIP extraído en carpeta nueva arrancó con título `EYRAX Password Studio · Pruebas`; se solicitó cierre normal. No comprueba una descarga completa mediante selectores WebView2. La captura renderer-copia-remota-edge.png es evidencia del renderer simulado.

## Entrega

`../../EYRAX-tauri-copia-remota-gnu-windows-x64.zip`. Extraer todos los archivos juntos y ejecutar `EYRAX-Tauri.exe`.

SHA-256: `F79E0B352615E31DA3A20A31CFC49073BD95CF2C5F0950DA326B1CDBB567E9CF`.

## Pendiente

Comparación de versiones y resolución gráfica del conflicto, invitaciones temporales, recorrido nativo completo, MSVC, cancelación y validación entre equipos físicos. Las operaciones de red mantienen el mutex y pueden retrasar el bloqueo por inactividad. La recopilación sigue acotada a 32 páginas; no se presenta una copia parcial como revisión final.

No se contactó un servidor o cuenta de producción. No se garantiza borrado de copias administradas en WebView. Graphify omite SQL por tree_sitter_sql ausente y documentos/imágenes por code-only. Android, passkeys, extensión Opera/GX e identidad de producción continúan pendientes. Usar únicamente datos ficticios durante el desarrollo.
