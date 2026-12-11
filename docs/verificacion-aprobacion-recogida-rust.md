# Aprobación del propietario y recogida TLS — Rust

21 de noviembre de 2026.

Cada revisión genera un approval_id nuevo, aleatorio de 128 bits, que solo pertenece al propietario. La aprobación explícita valida ese identificador, ticket, contexto, revisión de bóveda y vigencia. Conserva la revisión, sin copiar la contraseña. La recogida exige el contexto exacto y una aprobación válida; consume revisión y ticket antes de responder. No permite una segunda liberación ni retransmisión tras error de red.

El puente compartido opcional usa un despachador Weak<Mutex<Session>> con try_lock; no conserva una sesión fuerte ni espera su mutex. La recogida no cuenta como actividad. Se deniega si venció la inactividad. La respuesta serializa referencias al Credential en un Vec con Zeroizing, sin Value intermedio que clone la contraseña. No garantiza limpiar buffers del sistema/TLS.

Pruebas efectivas:
- Rojo por APIs ausentes: work/approbation-red.log y work/collecte-tls-red.log.
- 37 pruebas aprobadas en la verificación final: 13 biblioteca (incluye sincronización/resolución y cierre del propio worker), 5 host, 8 TLS, 8 Session/revisión, 3 bandeja. Registro work/approbation-final.log.
- La prueba compartida usa TLS real: antes de aprobar devuelve pending_owner; rechaza confirmed inyectado por el navegador; si Session está ocupada falla sin esperar; después de aprobar entrega usuario/contraseña ficticios una vez; segunda recogida rechazada.
- La prueba de identificador comprueba renovación por revisión, identificador antiguo rechazado, confirmación falsa, documento distinto, cambio de revisión de bóveda y consumo único.
- La destrucción del puente dentro del worker revoca y termina sin intentar esperar su propio hilo; prueba dedicada aprobada.
- Formato y Clippy del workspace, todos los targets/features con -D warnings, aprobados. Cobertura agregada no medida.
- Graphify local sin LLM: 1472 nodos, 2909 relaciones, 74 comunidades.

Decisión: docs/adr/0004-recogida-aprobada.md. Contratos browser-approval-v1/browser-channel-v1 y modelo de amenazas actualizados.

Alcance pendiente: Tauri sigue iniciando el puente de metadatos predeterminado. No hay aprobación por IPC ni recogida en el host/extensión. El modo compartido y la aprobación están verificados en Rust, no expuestos al usuario todavía. Falta conectarlos a la interfaz, validar estrictamente las respuestas de credencial en el host, comprobar el documento vivo antes del relleno y probar Opera/GX. No se produjo un ZIP/EXE nuevo por este incremento; los paquetes anteriores no incluyen estos cambios. Beta incompleta y solo datos ficticios.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
