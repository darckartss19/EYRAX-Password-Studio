# Verificación: host y bandeja de solicitudes

21 de noviembre de 2026.

El host admite prepare_fill con contexto de página estricto y cancel_fill con identificador hexadecimal de 32 caracteres. Usa el ID de extensión autorizado al compilar y el paquete privado de emparejamiento para contactar al servidor local mediante TLS mutuo. No admite aprobación, elección de entrada ni entrega de credenciales. Las respuestas se deserializan con campos estrictos y se reconstruyen antes de enviarlas al navegador.

Pruebas efectivamente ejecutadas:
- Prueba previa falló por InvalidData al no existir la operación (work/host-bandeja-red.log; antes se corrigió un error de tipo en la prueba).
- Cinco pruebas del host aprobadas: origen exacto, protocolo, ida y vuelta de metadatos/cancelación, rechazo de respuestas inesperadas y estado diagnóstico (work/host-bandeja-green.log).
- Una integración explícita aprobada con ejecutable real, tuberías nativas y TLS real: solicitud observable en Session y cancelación. Conserva también el recorrido diagnóstico desde JavaScript mediante adaptador de la API del navegador (work/host-bandeja-proceso.log). Solo se usaron datos ficticios e ID sintético.
- Formato y Clippy del workspace con todos los targets/features aprobados (work/host-bandeja-clippy.log).
- Se recompiló el host sin ID de extensión y se verificó que rechaza el ID sintético con salida 1, sin stdout/stderr (work/host-bandeja-denegado.log vacío).
- Graphify actualizado localmente: 1419 nodos, 2778 relaciones, 65 comunidades.

No se registró el host en Opera/GX, no se distribuyó un paquete nuevo y la extensión aún no expone estos comandos en su interfaz. Falta conectar la solicitud desde JavaScript, la aprobación del propietario y la entrega de un solo uso. La beta sigue incompleta. No se midió cobertura agregada.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima del repositorio outputs/EYRAX.
