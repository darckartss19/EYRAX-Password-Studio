# Plan de pruebas de Opera y Opera GX

Ejecutar cada caso por separado y registrar versión exacta de Opera, Opera GX, Windows, extensión y host. Usar un perfil de prueba, formularios controlados con HTTPS y credenciales ficticias. Opera documenta mensajería nativa. La disponibilidad y el registro del host se comprobarán en cada navegador. [Documentación de Opera](https://help.opera.com/en/extensions/message-passing/)

| Caso | Resultado esperado | Opera | Opera GX |
| --- | --- | --- | --- |
| Instalación y permisos | Manifest V3 carga y la solicitud coincide con los permisos mínimos previstos. | Pendiente | Pendiente |
| Host nativo | La extensión autorizada se conecta. Un ID ajeno se rechaza. La ausencia del host muestra un error recuperable. | Pendiente | Pendiente |
| Autocompletado autorizado | Una acción explícita entrega únicamente el elemento elegido al documento y origen HTTPS autorizados. | Pendiente | Pendiente |
| Origen o marco diferente | Un formulario en otro origen o un marco de origen distinto queda sin rellenar. | Pendiente | Pendiente |
| Navegación y recarga | Cambiar de documento entre autorización y entrega invalida la solicitud. | Pendiente | Pendiente |
| Bloqueo y desconexión | El bloqueo o la caída del host invalida autorizaciones pendientes. | Pendiente | Pendiente |
| Revocación | Una extensión desvinculada debe emparejarse de nuevo antes de recibir datos. | Pendiente | Pendiente |
| Propuesta y descarte | Descartar una propuesta mantiene la revisión. La escritura exige confirmación del propietario. | Pendiente | Pendiente |

Cada ejecución conserva los pasos, el resultado observado y la versión. Registrar passkeys en una matriz independiente cuando exista su implementación.
