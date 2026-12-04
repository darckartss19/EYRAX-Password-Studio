# Aprobación de autocompletado v1

Estado al 21 de noviembre de 2026: Tauri permite preparar/cancelar una revisión de metadatos desde su ventana local. Session añade aprobación explícita mediante un approval_id aleatorio nuevo por preparación. Ese identificador se entrega solo a la vista del propietario; no se envía al navegador. Una preparación nueva invalida el identificador anterior. Aprobar conserva únicamente la revisión y un indicador de aprobación, sin copiar la contraseña.

Session::fetch_browser_credential compara el contexto fresco completo con el ticket autenticado, exige aprobación y consume la revisión antes de liberar. El ticket se consume antes de la respuesta de red: hay como máximo una liberación, sin garantía de recepción. Error de red requiere nueva solicitud y revisión. Cambio de revisión de bóveda, expiración, cancelación o contexto distinto impiden la recogida.

El puente compartido opcional ejecuta la recogida mediante Weak<Mutex<Session>> y try_lock, sin esperar al mutex ni conservar la sesión. La respuesta de credencial se serializa desde referencias a un Credential y dentro de Zeroizing<Vec<u8>>, sin Value JSON intermedio con copias de los secretos. Probado con datos ficticios sobre TLS real. Tauri inicia ahora el puente compartido y expone aprobación local por IPC, con casilla explícita. El host y el módulo JavaScript admiten recogida validada y la ventana persistente v0.6.0 conecta la acción de recogida y relleno. La instalación real en Opera/GX sigue pendiente. El formato de cifrado de bóveda no cambia.

Los apartados siguientes documentan la primitiva original y la evidencia histórica; las menciones de integración futura no sustituyen el estado anterior.
## Invariantes implementadas

- La revisión selecciona una sola entrada activa y no contiene contraseña ni clave de bóveda.
- Vincula ID de extensión, ID de conexión asignado por el futuro canal autenticado, pestaña, marco principal y documento con la sesión y revisión exactas de la bóveda.
- Desde la revisión G02 del 20 de noviembre, incluye también FormTarget: acción POST del mismo origen e índices exactos de formulario, usuario y contraseña. Cualquier diferencia invalida la revisión. La futura UI y el canal deberán transmitir y mostrar estos mismos campos; todavía no existe esa integración.
- Exige origen HTTPS exacto. Se compara con la URL guardada de esa entrada, normalizando mayúsculas del host y puerto 443. Puerto distinto, subdominio distinto, usuario incrustado, HTTP, host con punto final o puerto inválido se rechazan. IPv6 y nombres ASCII punycode están probados.
- La primitiva actual exige URL ASCII sin fragmento ni barra inversa y un origen canónico sin ruta ni barra final. No realiza conversión IDNA: usar punycode. Es una restricción conservadora explícita, pendiente de la integración completa de URLs internacionales.
- La revisión es un objeto Rust privado, sin Clone ni serialización; `release` lo consume incluso si falla. No es un token reutilizable enviado al navegador.
- La entrega exige confirmación explícita y tiempo monotónico anterior a 30 segundos. Tiempo anterior a la preparación, cambio de documento/conexión/origen, cambio de revisión o reapertura de la misma bóveda se rechazan.
- La respuesta contiene solamente usuario y contraseña elegidos, con ZeroizeOnDrop. No se incluyen historial, TOTP, clave maestra ni otras entradas. La revisión no permite escribir cambios.
- Session conserva como máximo una revisión, descarta la anterior antes de preparar otra, y la elimina al cancelar, bloquear o suspender. No permite preparar ni liberar con propuesta de contraseña pendiente. La entrega consume la revisión de Session antes de verificarla, también en error.

## Fronteras de confianza pendientes

Los campos Context no autentican a su emisor. Solo el futuro puente autenticado deberá crear `connection_id` y aceptar contextos de la extensión emparejada; nunca derivarlo de mensajes de la página. Los argumentos `confirmed` e Instant se producirán dentro del escritorio, no desde JSON del navegador. La UI debe mostrar origen, entrada y destinatario antes de aprobar. No debe interpretar una petición de la extensión como aprobación.

Después de aprobar hay que revalidar y entregar en el documento exacto, usando las APIs del navegador. Este módulo no demuestra que un documento continúe abierto ni evita por sí solo la carrera entre aprobación y escritura del formulario. Bloqueo, desconexión y revocación deben cancelar solicitudes en el futuro puente. El proceso nativo no debe abrir una bóveda de forma independiente para eludir el bloqueo de escritorio. Los secretos deben evitar logs, almacenamiento y clipboard, y borrarse al completar o cancelar la entrega.

## Verificación · 2026-11-19

Pruebas escritas antes de implementar las APIs, con fallo inicial de compilación por APIs ausentes. Cuatro pruebas del motor correctas y dos pruebas de Session correctas. Cubren elección, confirmación, caducidad, contexto, cambios, reapertura, papelera, cancelación, bloqueo, suspensión/reanudación y propuesta pendiente. El caso adicional `https://example.invalid:65536` detectó que `http::Uri::port()` devuelve None para un puerto fuera de rango; se corrigió leyendo y validando explícitamente el sufijo de la autoridad. El caso ahora pasa junto con puertos distintos e IPv6.

```powershell
cargo test --locked -p eyrax-vault --test browser_fill
cargo test --locked -p eyrax-desktop-session --test browser_fill
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
```

También se ejecutó `cargo test --locked -p eyrax-desktop-session --test session -- --test-threads=1`: las 12 pruebas de regresión de sesión pasaron (106.95 s). Total de este incremento: 4 pruebas nuevas del motor + 2 nuevas de Session + 12 de regresión, todas correctas. Formato y Clippy correctos. Cobertura no medida. No se repitió toda la suite del workspace.

No es una auditoría externa ni una prueba de autocompletado integrado. Opera GX 139.0.6053.63 fue localizado en este equipo; no se ha probado la instalación o conexión real de la extensión. Todas las credenciales utilizadas en las pruebas son ficticias.
