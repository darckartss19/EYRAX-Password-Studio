# Emparejamiento diagnóstico Tauri · 2026-11-20

Incremento experimental con datos ficticios. Implementación y pruebas de Codex; la revisión estática previa de Gemini sirvió para orientar riesgos, no ejecutó estas pruebas. No constituye una auditoría externa ni completa la extensión.

## Flujo implementado

La bóveda debe estar abierta. El propietario introduce un ID de extensión válido y confirma expresamente el inicio. Session crea DiagnosticBridge, cuyo worker solo posee LocalServer y nunca recibe referencia a Vault/Session. Responde únicamente a una consulta status versionada sobre mTLS, con vault_connected=false. El frontend recibe el paquete secreto en un tipo de respuesta propio, lo muestra enmascarado y permite revelarlo bajo acción explícita.

Cerrar limpia el campo y solicita revocación. Un resultado tardío después de cerrar se descarta y se solicita detener otra vez. Los errores de revocación no se ocultan: se pide bloquear antes de continuar. El backend revoca el puente al bloquear, suspender y adoptar otra bóveda. El paquete no se guarda automáticamente en disco, logs o clipboard. Al ser JSON transferido a WebView, no se garantiza borrado físico de copias temporales o GC.

El handshake TLS tiene ahora un presupuesto de 3 s. Tras completarlo, el canal de aplicación dispone de un plazo absoluto de 35 s. El worker procesa solicitudes diagnósticas secuencialmente y no interpreta peticiones de lectura/escritura de bóveda. Esto reduce la espera por un peer silencioso, pero no certifica resistencia a inundación local.

## Verificación realizada

| Comprobación | Resultado |
| --- | --- |
| Canal mTLS | 7 pruebas correctas, incluido peer que no envía ClientHello y worker diagnóstico |
| Session browser_fill | 3 pruebas correctas, incluida confirmación, parada, suspensión/reanudación y bloqueo con paquetes invalidados |
| Tauri MockRuntime | 17 pruebas correctas; origen ajeno y falta de confirmación rechazados, lock revoca el listener |
| Renderizador Edge con IPC simulado | PASS: enmascarado/revelación, error/reintento, cierre y respuesta tardía tras Escape |
| JavaScript | node --check correcto |
| Clippy workspace y Tauri | Correctos con -D warnings |
| Compilación GNU | Correcta; advertencia del enlazador sobre múltiples manifiestos .rsrc |
| Paquete extraído y ejecutado | Ventana EYRAX Password Studio · Pruebas observada; cierre normal correcto |
| Features distribuidas | Sin sync-local-test |

Las pruebas del renderizador no demuestran IPC nativo, TLS ni Windows UI Automation. Las nativas usan el handler real con MockRuntime y una Session cifrada ficticia; no abren un navegador real. Las pruebas de worker usan sockets TLS reales. Captura revisada: apps/tauri/design/renderer-emparejamiento-dialogo-edge.png.

Regresiones adicionales terminadas: 12 pruebas de Session correctas (108.05 s) y 3 de comparación/resolución correctas (52.65 s). También pasó la prueba explícita de subprocess del host con ID sintético, paquete emitido por una Session real cifrada ficticia y respuesta del worker de producto. Esta prueba no usa un servidor que fabrique la respuesta; se verifica además que detener Session invalida el paquete. Después se recompila el host sin ID para mantener denegación por defecto.

## Reproducción

Entregable: EYRAX-tauri-emparejamiento-gnu-windows-x64.zip en outputs de la tarea. SHA256: `9135D000C41A7068320C5EB408F3B218D33B3D1396492D9CBCCD9D0CCAC40B60`. El arranque acredita proceso/ventana, no un recorrido manual de emparejamiento con el navegador. Graphify actualizado: 1367 nodos, 2663 relaciones y 63 comunidades; SQL omitido por falta de tree_sitter_sql.

```powershell
cargo test --locked -p eyrax-desktop-session --test browser_channel
cargo test --locked -p eyrax-desktop-session --test browser_fill
cargo test --locked -p eyrax-desktop-session --test session -- --test-threads=1
cargo test --locked -p eyrax-desktop-session --lib comparison::tests -- --test-threads=1
cargo test --locked --manifest-path apps/tauri/src-tauri/Cargo.toml
cargo build --locked --manifest-path apps/tauri/src-tauri/Cargo.toml
```

test_renderer.py requiere Python, Playwright y Edge; usar --screenshot con una ruta de destino.

| Antes | Después | Motivo |
| --- | --- | --- |
| Sin acción visible de emparejamiento | Formulario con ID y confirmación obligatoria | Iniciar el listener solo por decisión del propietario |
| Sin paquete visible | Campo enmascarado, revelación explícita y limpieza al cerrar | Controlar la exposición del material de autenticación |
| Sin cancelación del puente desde UI | Cerrar y revocar, con aviso si falla | Relacionar la duración del puente con una acción visible |

## Pendiente

Importar el paquete en la extensión, registro e instalación real del host en Opera/GX, comprobación del recorrido con WebView2 y navegador reales, política final de provisión/persistencia de pares, correlación de solicitudes y aprobación de cada entrega de credenciales. No se ha habilitado autocompletado. No se midió cobertura ni se repitió la suite completa de bóveda.
