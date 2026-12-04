# Canal local mTLS v1 · 2026-11-20

Implementación interna en `crates/desktop-session/src/browser_channel.rs`. Tauri ya permite iniciar un DiagnosticBridge desde una Session abierta mediante ID y confirmación explícita. El diálogo muestra el paquete enmascarado y revoca al cerrar; Session revoca al bloquear/suspender/adoptar otra bóveda. La extensión v0.5.0 importa paquetes para estado, solicitud y cancelación. Un puente compartido opcional ya permite fetch_fill mediante contexto fresco y aprobación exclusiva del propietario; fue probado con TLS real y datos ficticios. Tauri ya inicia el modo compartido y admite aprobación local. El host y el módulo JavaScript admiten recogida validada; falta la acción de relleno de la extensión. No hay autocompletado integrado.

## Decisión y límites

Se reutilizan rustls 0.23.46 con ring y rcgen 0.14.10, ya presentes en el lockfile. Se exige TLS 1.3 y ALPN eyrax-local-v1. Cada LocalServer genera certificados/clave de servidor y cliente, escucha en una dirección IPv4 loopback con puerto efímero, y confía únicamente en el certificado ancla del cliente que acaba de emitir. El cliente usa solo el certificado ancla del servidor contenido en su paquete y el nombre TLS localhost. No se desactiva verificación ni se usan raíces del sistema. Es confianza mediante anclas exclusivas, no una comparación adicional de igualdad DER del certificado hoja; G01 dejó este requisito pendiente de precisar.

El paquete versionado JSON incluye ID de extensión, puerto, certificados DER y clave privada cliente. No admite campos desconocidos y está limitado a 16 KiB. No incluye la clave maestra ni contraseñas de la bóveda. La posesión de este paquete permite autenticarse: debe entregarse solo mediante una futura acción explícita y confiable de emparejamiento, sin logs ni archivos ordinarios. Se admite exportarlo repetidamente mientras LocalServer siga activo; no afirmar que el paquete es de un solo uso. No existe todavía una política de caducidad independiente del ciclo de vida del servidor.

La comprobación del ID del paquete y el origen compilado del host no demuestra por sí sola la identidad de procesos locales. El canal autentica posesión de la clave del par. Poner un ID en un certificado no protege frente a quien haya robado el paquete. Antes de conectar secretos hacen falta la entrega confiable de ese paquete, aprobación por operación, vínculo con el ciclo de bloqueo y pruebas integradas.

## Plazos y revocación

accept espera conexiones durante un máximo aproximado de 5 s, mediante sondeo de listener no bloqueante. Se mantienen hasta cuatro sockets simultáneos registrados, incluidos handshakes; el llamador futuro debe definir concurrencia y defensa frente a clientes lentos. Los sockets aceptados se vuelven explícitamente bloqueantes en Windows antes del handshake.

El handshake tiene un plazo de 3 s; después de completarlo, cada conexión tiene un plazo absoluto de aplicación de 35 s, aplicado antes de lecturas/escrituras de red. Es una cota deliberada para operaciones cortas, no una sesión persistente ilimitada. La arquitectura de aplicación deberá confirmar si mantiene ese contrato o separa presupuesto de handshake y operación. No hay protocolo HTTP o fallback sin TLS.

revoke marca el servidor, interrumpe los sockets activos, invalida exportación/accept y borra el paquete. La envoltura del servidor comprueba revocación antes y después de leer y borra el buffer del llamador si la observa al volver. También rechaza escrituras posteriores. Drop llama revoke. No puede retirar datos ya enviados o ya entregados al llamador; la futura autorización de aplicación debe sincronizarse con el bloqueo. El cierre normal todavía no tiene una operación explícita close_notify y no se garantiza destrucción inmediata de todos los buffers internos de TLS.

## Evidencia disponible

Cinco pruebas de integración correctas: intercambio mTLS, paquetes/IDs/versiones inválidos, certificados y clave ajenos (incluida identidad cliente completa distinta), texto plano rechazado y revocación de canal con solicitudes pendientes. La prueba unitaria de DeadlineSocket verificó rechazo inmediato al vencer el plazo, sin esperar 35 s. No se ha probado resistencia a saturación ni se ha demostrado atomicidad de revocación a nivel de entrega de secretos.

El 20 de noviembre, la integración del host añadió una prueba real de subprocess con stdin/stdout binarios y socket mTLS: consulta paired_diagnostic correcta, sin credenciales. Pruebas del manejador del host rechazan versión inesperada, bóveda conectada y campos adicionales como password. Clippy del workspace correcto; no se ha repetido toda la suite de bóveda por este incremento. No se midió cobertura del canal.

Fuentes consultadas durante el diseño: [rustls](https://docs.rs/rustls/0.23.41/rustls/) y [rcgen](https://docs.rs/rcgen/latest/rcgen/fn.generate_simple_self_signed.html). La versión usada en compilación es la del Cargo.lock indicada arriba. La revisión estática de Gemini y el triaje de Codex están en tasks/gemini/G01-triaje-codex.md; siguen pendientes aspectos antes de habilitar credenciales reales.

## Estado del puente compartido · 2026-11-21

status devuelve paired_diagnostic + vault_connected=false para el modo predeterminado de metadatos, y paired_bridge + vault_connected=true para el modo compartido con Session. El host y native.mjs aceptan exclusivamente esas parejas exactas, versión 1 y campos conocidos. Una respuesta de estado no constituye aprobación ni entrega. Tauri inicia el modo compartido; cada cuenta requiere revisión y aprobación local propias. El host reenvía fetch_fill con validación estricta y la ventana persistente v0.6.0 conecta recogida/relleno con revalidación.
