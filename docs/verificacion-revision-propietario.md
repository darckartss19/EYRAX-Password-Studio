# Revisión del propietario ligada a la solicitud

21 de noviembre de 2026.

Session incorpora prepare_browser_request y release_browser_request, ambas internas de Rust. La preparación obtiene el contexto del ticket autenticado guardado por el puente; no acepta un contexto arbitrario desde la interfaz. La entrada es elegida por el propietario y el núcleo exige el mismo origen HTTPS exacto. La vista serializable contiene metadatos de solicitud/entrada y revisión de bóveda, sin contraseña ni clave privada.

La liberación consume la revisión, exige confirmación explícita, ticket todavía pendiente, plazo vigente y revisión/sesión de bóveda originales. Se comprueba que el ticket pueda consumirse después de obtener la credencial; si una cancelación ganó la carrera, la credencial se descarta y su tipo borra sus campos al destruirse. El método de liberación anterior no puede usarse para saltar la vinculación de un ticket. Bloquear, suspender, parar o reiniciar el emparejamiento cancela la revisión.

Pruebas efectivas: compilación roja por métodos ausentes (work/revision-propietario-red.log), después 27 pruebas relacionadas aprobadas (5 host, 8 TLS, 6 Session, 3 bandeja y 5 núcleo; work/revision-propietario-green.log). Se corrigió un instante de prueba anterior a la creación de un ticket nuevo: el rechazo de reloj inverso era correcto. Tras centralizar la limpieza al bloquear/suspender se repitieron las 6 pruebas Session y Clippy con todos los targets/features, aprobados (work/revision-propietario-final.log). No se midió cobertura agregada.

Casos nuevos: entrada de otro origen rechazada, DTO sin contraseña, ticket equivocado consume revisión, ruta de liberación general bloqueada para tickets, confirmación falsa consume revisión, entrega interna única, cambio de revisión, caducidad, cancelación/reemplazo, revocación y bloqueo.

Graphify local actualizado sin LLM: 1447 nodos, 2858 relaciones, 68 comunidades.

Límites: no hay comando IPC nuevo de aprobación ni respuesta de credencial por TLS/host. release_browser_request retorna una credencial solo a su llamador Rust; no acredita que el documento del navegador siga vigente. La integración debe revalidarlo de nuevo antes de la entrega y del relleno. Falta conectar revisión a la interfaz del propietario y completar transporte de entrega, empaquetado y pruebas reales. El ZIP de extensión v0.5.0 no cambia y la beta sigue incompleta.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
