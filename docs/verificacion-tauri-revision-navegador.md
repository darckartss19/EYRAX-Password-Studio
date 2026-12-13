# Revisión de cuenta desde Tauri

21 de noviembre de 2026.

El escritorio incorpora prepare_browser_request y cancel_browser_review. La ventana local puede elegir una entrada del mismo origen entre las activas y preparar una revisión que muestra cuenta, usuario, URL guardada, sitio, destino y revisión de la bóveda. La selección inicial es vacía. Los valores se insertan como texto. No existe un comando nuevo para aprobar ni enviar credenciales al navegador.

Cambiar selección, actualizar, cerrar o bloquear limpia/cancela la revisión. Una respuesta de preparación recibida tras cerrar se descarta y pide cancelar en Rust. Sin entradas compatibles se explica el motivo. El foco pasa al encabezado de revisión después de prepararla.

| Before | After | Why |
| --- | --- | --- |
| Solo metadatos del navegador | Elección explícita de una cuenta compatible | Relacionar solicitud y cuenta sin selección automática |
| Sin revisión en la ventana | Cuenta y destino juntos, sin contraseña | Dar al propietario información para revisar |
| Preparación tardía sin consumidor | Descartar respuesta y cancelar revisión | Evitar conservar autorización huérfana |

Pruebas efectivas:
- Rojo IPC por comando ausente: work/revision-owner-ipc-red.log.
- Rojo gráfico por controles ausentes: work/revision-owner-ui-red.log.
- 18 pruebas Tauri aprobadas (work/revision-owner-ipc-green.log). El caso nuevo utiliza solicitud por TLS mutuo real, dispatch Tauri con runtime simulado, rechazo de origen externo, campos extra y entrada de otro sitio; verifica ausencia de contraseña, cancelación y bloqueo.
- Suite gráfica Edge aprobada con IPC simulado (work/revision-owner-ui-green.log): selección vacía, error/reintento, metadatos con HTML como texto, foco, cambio de selección y respuesta tardía al cerrar. node --check aprobado.
- Compilación del ejecutable Windows aprobada (work/revision-owner-build.log), con la advertencia conocida del enlazador GNU sobre múltiples manifiestos .rsrc. No se afirma compilación libre de advertencias.
- Se arrancó el EXE recién preparado, se detectó el título inicial y se cerró normalmente sin abrir una bóveda. Esto no prueba el flujo gráfico completo contra el motor nativo.
- Graphify local sin LLM: 1459 nodos, 2868 relaciones, 77 comunidades. No se midió cobertura agregada.

Entregable en outputs de la tarea: EYRAX-tauri-revision-navegador-gnu-windows-x64.zip. Incluye EYRAX-Tauri.exe, WebView2Loader.dll y README. SHA256 42D93931B67AC6CB8DB97386B10AD2E18943463B4BA68B45F954C1AC2AE64F49. Compilación experimental GNU, requiere runtime WebView2. El host específico de la extensión no está incluido ni registrado.

Captura de prueba: work/renderer-revision-propietario-edge.png, con datos ficticios. La extensión v0.5.0 puede enviar metadatos al host actualizado desde el código. Falta aprobar desde interfaz, entregar una sola vez con revalidación inmediata, instalar y probar Opera/GX y completar las demás fases de la beta. No se considera producto listo para credenciales reales.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
