# Descarga cifrada en Tauri · 2026-11-19

Incremento realizado en solitario. Se reutilizó SyncClient y el paquete de transferencia existentes mediante un módulo nuevo del puente de sesión. No completa la sincronización ni la beta.

## Implementación

`crates/desktop-session/src/sync.rs` valida servidor HTTPS sin rutas/credenciales, token temporal acotado, UUID no nulos y código de transferencia de 64 caracteres hexadecimales. Token y código se mantienen en Zeroizing dentro del acceso Rust. La clave de sincronización se descifra con el paquete vinculado a bóveda y dispositivo y no se devuelve al frontend.

El puente rechaza sesiones bloqueadas, cambios sin guardar y destinos existentes. El motor existente rechaza revisiones locales sin sincronizar, autentica todas las páginas recogidas antes de adoptar datos y publica un archivo nuevo sin sobrescritura. Un fallo conserva la bóveda. Si no hay operaciones nuevas, no crea archivo. El informe contiene revisión remota, existencia de copia y páginas pendientes. Los errores de revisión se traducen a un mensaje de conflicto comprensible.

Tauri añade Descargar cambios: los selectores nativos eligen paquete y destino; el frontend no proporciona rutas. Token y código son campos ocultos temporales, limpiados al enviar o cerrar. No se almacenan en preferencias ni se pasan por argumentos de procesos. No hay garantía de borrado de copias administradas en JavaScript o de buffers de bibliotecas de red. La interfaz distingue copia guardada, ausencia de novedades y necesidad de repetir la descarga.

## Verificación efectivamente realizada

| Comprobación | Resultado |
| --- | --- |
| Prueba inicial antes de implementar el módulo | Falló por tipos de sincronización todavía inexistentes |
| `cargo test --locked -p eyrax-desktop-session sync::` | 2 pruebas pasadas en ejecución final: acceso inválido y protección local; recorrido TLS con snapshot autenticado, archivo reabierto, ausencia de novedades, HTTP 401, JSON inválido, destino existente, código incorrecto y cambios locales guardados/no guardados |
| Servidor TLS de prueba | Local, certificado efímero, token y datos ficticios; comprueba ruta y cabecera Bearer. El primer intento falló por socket heredado no bloqueante en Windows; el fixture se corrigió a modo bloqueante y pasó |
| Suite Tauri MockRuntime | 11 pruebas pasadas; incluye rechazo de ruta de paquete enviada por frontend y rechazo de descarga bloqueada/sucia antes de selectores |
| Clippy workspace todos los targets/features y `-D warnings` | Pasó, repetido tras la traducción de errores |
| Clippy Tauri todos los targets y `-D warnings` | Pasó, repetido tras la traducción de errores |
| Formato Rust | Ejecutado en ambos manifiestos |
| Renderer Edge con IPC simulado | Pasó: error que conserva entrada, limpieza de token/código, cancelación, copia adoptada, aviso de páginas pendientes y resultado sin novedades; mantiene flujos previos |
| `node --check apps/tauri/ui/app.js` | Pasó |
| Compilación GNU | Pasó con advertencia conocida `.rsrc merge failure: multiple non-default manifests` |
| `cargo tree --locked` del manifiesto Tauri, features de producción | No contiene `sync-local-test`; la distribución no incorpora confianza configurable para el certificado del fixture |
| Graphify code-only, backend none | Actualizado: 1069 nodos, 2025 relaciones y 64 comunidades |

La suite MockRuntime se ejecutó antes de la última traducción del error Stale a SyncConflict; después se repitieron las pruebas del puente afectadas, ambos Clippy y la compilación nativa. No se repitió la suite completa del motor, ASP.NET/PostgreSQL ni dispositivos físicos. No se midió cobertura ni se realizó una auditoría externa nueva. Las dependencias rcgen/rustls y sync-local-test añadidas al puente se usan para sus pruebas.

El ZIP extraído en carpeta nueva arrancó con título `EYRAX Password Studio · Pruebas`; se solicitó cierre normal. Esa prueba no verifica selectores ni descarga desde WebView2. La captura renderer-descarga-edge.png usa IPC simulado; la prueba TLS del puente sí usa transporte real local.

## Entrega

`../../EYRAX-tauri-descarga-gnu-windows-x64.zip`. Extraer todos los archivos juntos y ejecutar `EYRAX-Tauri.exe`.

SHA-256: `ADE231F92C87DB58B33F749330E8EA06EAF145A629ECB7A1C2DF194387525E42`.

## Pendiente

Esta acción requiere un paquete previamente creado y un dispositivo ya autorizado. No publica, no autoriza dispositivos, no crea paquetes y no resuelve conflictos. El token temporal se introduce en la interfaz; OAuth/identidad de producción sigue pendiente. No se contactó una cuenta o servidor de producción.

El cliente verifica TLS y no sigue redirecciones. Recoge hasta 32 páginas con límite de 30 segundos por petición; no hay cancelación y el mutex puede retrasar el bloqueo por inactividad mientras termina. Falta recorrido nativo completo, MSVC, servidor de confianza y dos equipos físicos. Graphify sigue omitiendo SQL por tree_sitter_sql ausente y documentos/imágenes por code-only.

Siguiente trabajo: envío con operación pendiente recuperable e idempotente en Tauri; después alta/transferencia de dispositivos e invitaciones. Android, passkeys, extensión Opera/GX y validación operativa continúan pendientes. Solo usar datos ficticios durante este desarrollo.
