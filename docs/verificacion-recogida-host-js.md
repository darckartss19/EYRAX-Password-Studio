# Recogida mediante host y JavaScript

21 de noviembre de 2026.

El host admite fetch_fill con versión, paquete privado, ticket y contexto de página estrictos. No acepta aprobación ni cuenta/contraseña/ruta del navegador. Session conserva la decisión del propietario. El host verifica versión/estado, correlación exacta del ticket, campos conocidos y límites de usuario/contraseña (1024 bytes UTF-8, sin controles, contraseña no vacía). Solo vuelve a serializar el DTO validado: no reenvía respuestas arbitrarias del par.

El DTO de credencial usa ZeroizeOnDrop y los buffers seleccionados de red/salida usan Zeroizing. Errores de deserialización, bibliotecas, SO o terminación del proceso no tienen garantía de borrado físico completo.

fetchFillRequest valida mensaje completo, contexto y respuesta, limpia la referencia al paquete y las credenciales de respuestas inválidas o tardías. Copia los campos permitidos a un objeto del llamador y vacía las referencias de la respuesta de la API. El llamador debe limpiar ese objeto tras la entrega; asignar cadenas vacías no garantiza borrar la memoria física de JavaScript.

Se añadió un límite absoluto de 10 segundos al proceso del host, incluyendo tuberías y TLS. Una tubería atascada termina con código 1 sin salida fuera del protocolo. El límite usa un worker descartable; al vencer puede terminarlo sin ejecutar todos sus destructores. El host no mantiene una bóveda abierta por su cuenta ni guarda credenciales entre solicitudes.

Pruebas efectivas:
- Rojo de host por acción todavía no admitida: work/host-recogida-red.log. Verde: 6 pruebas del host, work/host-recogida-final.log. La tabla nueva rechaza campos extra, ticket/versiones incorrectos, tipos incorrectos, contraseña vacía/larga/con controles y credencial escondida en estado pendiente.
- Rojo JavaScript por función ausente: work/recogida-js-red.log. Verde: 26 pruebas Node, work/recogida-js-green.log, incluidas limpieza tras timeout/respuesta tardía, rechazo y fallo de runtime.
- 3 integraciones explícitas con ejecutable real/ID sintético: work/host-recogida-proceso.log. Incluyen: espera antes de aprobar, confirmed inyectado rechazado sin salida, aprobación desde Session, credencial ficticia una sola vez, segundo intento rechazado y recorrido JavaScript -> API adaptada -> host EXE -> TLS real -> Session aprobada. El adaptador no imprime la contraseña.
- El caso de stdin mantenido abierto falló primero al no existir límite (work/host-plazo-red.log, 15 s y limpieza del hijo de prueba) y pasó con terminación alrededor de 10 s sin cerrar stdin.
- Se retiró la variable del ID sintético, se recompiló el host normal y se verificó denegación por defecto sin stdout/stderr. Formato y Clippy del workspace con todos los targets/features y -D warnings aprobados, work/host-recogida-final.log.
- Graphify local sin LLM actualizado: 1487 nodos, 2937 relaciones, 73 comunidades. Cobertura agregada no medida.

Total: 35 pruebas automatizadas aprobadas (6 host + 3 integraciones de proceso + 26 Node). Las integraciones usan exclusivamente datos ficticios y adaptan la API del navegador; no demuestran instalación en Opera/GX.

Pendiente: botón de recogida/relleno en la ventana persistente, revalidación antes/después de recoger y antes de escribir, pruebas completas instaladas y nuevos paquetes. No se generó un ZIP/EXE distribuible actualizado. Los paquetes anteriores no contienen este flujo. Beta incompleta.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
