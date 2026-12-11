# Bandeja del navegador: comandos de escritorio

Fecha: 21 de noviembre de 2026.

Se añadieron pending_browser_request y cancel_browser_request al despacho de Tauri. Consultar no renueva el contador de inactividad. La consulta requiere bóveda desbloqueada; cancelar también. La respuesta solo contiene metadatos de la solicitud, sin credenciales. No hay comando nuevo para aprobar o liberar contraseñas.

Prueba previa: el nuevo caso falló por comando inexistente (work/bandeja-ipc-red.log). Tras implementar, la suite Tauri aprobó sus 17 pruebas (work/bandeja-ipc-green.log). Incluye origen externo rechazado, bandeja vacía, cancelación inexistente, campos desconocidos y acceso rechazado tras bloqueo. Las pruebas TLS/Session de la bandeja con una solicitud real se verificaron por separado en recuperacion-pruebas.log (20 pruebas). No se midió cobertura agregada de este incremento.

El enlazador GNU emitió su advertencia conocida sobre múltiples manifiestos .rsrc. No se ha generado ni publicado un ejecutable nuevo, ni se ha comprobado este flujo en Opera/GX.

Graphify actualizado localmente, sin backend LLM: 1410 nodos, 2756 relaciones, 65 comunidades. Registro work/bandeja-mapa.log.

Siguiente: vista de solicitudes en la interfaz y conexión del host y la extensión. La beta completa y el autocompletado desde la extensión siguen pendientes.

Las rutas work indicadas son relativas a la carpeta de la tarea, dos niveles por encima del repositorio outputs/EYRAX.
