# ADR 0004 — Recogida de credenciales aprobadas por el propietario

Estado: implementado en Rust y conectado al escritorio; recogida desde host/extensión pendiente. Fecha: 2026-11-21.

La revisión de una solicitud genera un approval_id aleatorio de 128 bits con el generador del proveedor ring de rustls ya instalado. Cada preparación sustituye el identificador anterior. El navegador solo conoce el ticket de solicitud; el identificador de aprobación pertenece a la vista local del propietario. El booleano de aprobación y el instante monotónico se producen en el escritorio, nunca en el JSON del navegador.

Aprobar no copia una contraseña: conserva revisión de bóveda/contexto, identificador y estado. La recogida exige contexto fresco exactamente igual y vuelve a validar revisión, sesión, plazo y propuesta pendiente con la primitiva del núcleo. Consume revisión y ticket antes de serializar. El resultado es como máximo una liberación; una pérdida de conexión puede perder esa entrega y exige iniciar de nuevo la solicitud, sin retransmisión automática de secretos.

El puente predeterminado continúa sin acceso a credenciales. El modo compartido instala un despachador cerrado sobre Weak<Mutex<Session>>, sin referencia fuerte permanente a la bóveda. Usa try_lock y falla de inmediato cuando la sesión está ocupada, porque detener el puente puede mantener ese mismo mutex mientras espera que termine el worker. La bandeja nunca se mantiene bloqueada durante la llamada al despachador. Las recogidas remotas no renuevan actividad y se deniegan tras el límite de inactividad de cinco minutos.

Si el worker conserva temporalmente el último Arc de Session, su destrucción puede ocurrir en ese worker. Drop revoca siempre el servidor, pero no intenta esperar su propio hilo. Una prueba dedicada ejecuta ese recorrido sin pánico ni atasco.

La respuesta de credencial serializa referencias a Credential, sin crear un Value JSON que clone los secretos, en un Vec protegido por Zeroizing. Credential borra sus cadenas al destruirse. Esto no garantiza borrado inmediato de los buffers internos de TLS, del sistema operativo ni de futuras cadenas JavaScript. La revocación no retira bytes ya enviados.

La aprobación local por IPC y el modo compartido de Tauri ya están conectados. El reenvío estricto del host y la función JavaScript de recogida están implementados y probados con adaptador. La acción de extensión v0.6.0 revalida antes/después de recoger y antes de escribir en el documento exacto. Falta validarla con permisos reales de Opera/GX. La correspondencia de metadatos no demuestra que un documento siga abierto: esa comprobación pertenece a las APIs del navegador. El sitio autorizado puede leer la credencial rellenada.
