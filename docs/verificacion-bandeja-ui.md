# Verificación de la vista de solicitudes del navegador

21 de noviembre de 2026.

Se añadió una sección al diálogo de emparejamiento con consulta manual, metadatos del sitio/formulario/documento y rechazo por identificador. Solo se habilita tras iniciar el puente. Los datos se insertan con textContent. Cerrar o bloquear limpia los datos; una época de vista descarta respuestas tardías. Rechazar usa el comando validado en Rust. No hay aprobación ni entrega de contraseñas desde esta sección.

| Before | After | Why |
| --- | --- | --- |
| Solo paquete privado | Solicitud y destino legibles | El propietario puede revisar los metadatos |
| Sin estado de consulta | Vacía, pendiente, error y rechazo | Da respuesta a cada acción |
| Respuesta tardía potencial | Se invalida al cerrar | Evita reponer metadatos tras cerrar |

Prueba roja: control de actualización ausente, registrada en work/bandeja-ui-red.log. Prueba verde: suite del renderer en Edge aprobada, registrada en work/bandeja-ui-green.log. Casos nuevos: bandeja vacía, HTML como texto, rechazo, error recuperable, cierre durante consulta y bloqueo con solicitud visible. La suite usa IPC simulado; no demuestra integración con el motor nativo ni con Opera/GX. node --check app.js aprobado. No se midió cobertura agregada.

Captura: work/renderer-bandeja-solicitud-edge.png. Se revisó visualmente el diálogo; permite desplazamiento cuando su contenido excede la ventana. Conserva foco visible y no añade animaciones.

Mapa local Graphify actualizado sin backend LLM: 1411 nodos, 2757 relaciones, 63 comunidades.

Pendiente: host/extensión para solicitar, aprobación explícita del propietario, entrega de un solo uso con revalidación del documento, pruebas completas y nuevo paquete ejecutable. Beta aún incompleta.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
