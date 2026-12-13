# Envío recuperable en Tauri · 2026-11-19

Incremento realizado en solitario con Ponytail, ECC, seguridad, UI/UX Pro Max, Emil y Graphify. La beta completa sigue pendiente.

## Implementación

Enviar copia cifrada requiere una bóveda guardada, datos temporales de acceso y un paquete cifrado vinculado a bóveda/dispositivo. Rust crea un UUID de operación y guarda el archivo `.eyrax-push` antes de contactar al servidor. El pendiente contiene metadatos de operación y ciphertext; no almacena token, clave ni frase maestra. Los selectores nativos controlan paquete, pendiente y destino nuevo.

Reintentar una operación pendiente existente recupera UUID y revisión base desde el archivo acotado y autentica su envelope con la clave/dispositivo elegidos. Antes de enviar se exige que el snapshot coincida con la bóveda abierta. No genera otro UUID ni otro cifrado. La API existente conserva el envío idempotente. El archivo pendiente no se elimina al confirmar.

Solo se informa éxito después de comprobar el recibo y guardar la copia local con checkpoint. Un error conserva el estado local y el pendiente; el aviso explica que puede haber aceptación remota sin confirmación local. Tras reiniciar hay que abrir la copia local guardada que originó el envío y seleccionar el mismo pendiente. Un snapshot cambiado se rechaza antes de enviar. No se sobrescriben archivos ni se fusionan conflictos.

La interfaz reutiliza el formulario de acceso de descarga, con título y ayuda específicos y opción explícita de reintento. Token/código se limpian al enviar o cerrar. No se garantiza borrado de sus copias administradas en WebView ni de buffers de bibliotecas de red.

## Pruebas efectivamente realizadas

| Comprobación | Resultado |
| --- | --- |
| Nueva prueba de puente antes de implementar upload_transfer | Falló por método inexistente |
| `cargo test --locked -p eyrax-desktop-session upload` | 2 pasadas: bóveda bloqueada/sucia sin publicar; TLS local con aceptación remota, fallo de escritura local, cierre/reapertura de sesión y reintento de bytes idénticos |
| Prueba TLS de subida | Comprueba POST y Bearer sintético; primera respuesta 201, reintento 200, conflicto 409; reabre copia cifrada con checkpoint 1, conserva pendiente y estado ante conflicto; rechaza un snapshot posterior distinto |
| `cargo test --locked -p eyrax-vault retries_identical_accepted_push` | 1 pasada; ampliada para recuperación automática, clave/dispositivo/bóveda incorrectos y metadatos alterados o UUID inválido |
| Suite Tauri MockRuntime | 11 pasadas; incluye rechazo de rutas de paquete/pendiente/destino desde frontend y rechazo de subida bloqueada/sucia antes de selectores |
| Renderer Edge con IPC simulado | Pasó: modo envío, opción reintentar, fallo conservando contexto, limpieza de token/código, transmisión de retry false/true, éxito local y vuelta a descarga sin checkbox activo |
| `node --check apps/tauri/ui/app.js` | Pasó |
| Clippy workspace todos los targets/features con `-D warnings` | Pasó |
| Clippy Tauri todos los targets con `-D warnings` | Pasó |
| Formato Rust en ambos manifiestos | Ejecutado |
| Compilación nativa GNU | Pasó con advertencia conocida `.rsrc merge failure: multiple non-default manifests` |
| Grafo de features de producción Tauri | No habilita sync-local-test |
| Graphify local code-only, backend none | 1078 nodos, 2038 relaciones y 58 comunidades |

Las pruebas Tauri se ejecutaron antes de ampliar el texto explicativo del error de envío; después se repitieron Clippy y compilación. La prueba del motor se repitió tras añadir los casos de metadatos alterados. No se repitió toda la suite del workspace ni ASP.NET/PostgreSQL. No se midió cobertura y no se realizó una auditoría externa nueva. Los servidores TLS, tokens y credenciales de prueba son sintéticos.

El ZIP extraído en carpeta nueva arrancó con título `EYRAX Password Studio · Pruebas`; se solicitó cierre normal. Eso comprueba proceso/ventana, no una subida completa en WebView2. La captura renderer-envio-edge.png usa IPC simulado; el puente sí se ejercitó mediante HTTPS real local.

## Entrega

`../../EYRAX-tauri-envio-gnu-windows-x64.zip`. Extraer todos los archivos juntos y ejecutar `EYRAX-Tauri.exe`.

SHA-256: `F21C998069C9743F46FE1D76B0888C74081217EE725EB555155BE2B3D96C246C`.

## Pendiente

Faltan alta/revocación de dispositivos, creación de paquetes desde Tauri, gestión gráfica de conflictos e invitaciones temporales. El token sigue siendo temporal introducido en la interfaz; falta identidad de producción. No se contactó una cuenta o servidor de producción.

También faltan recorrido nativo con selectores, MSVC, cancelación de operaciones, pruebas entre equipos y validación física. Una operación nativa mantiene la sesión ocupada y puede retrasar el bloqueo por inactividad. Graphify omite documentos/imágenes por code-only y SQL por falta de tree_sitter_sql.

El objetivo completo continúa con Android, passkeys, extensión Opera/GX y validación operativa. Usar únicamente datos ficticios durante el desarrollo.
