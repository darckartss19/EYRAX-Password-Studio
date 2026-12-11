# Aprobación explícita en la interfaz Tauri

21 de noviembre de 2026.

Tauri inicia ahora el puente compartido mediante una referencia Weak a su Session. approve_browser_request exige request_id, approval_id y confirmed; el identificador pertenece a la revisión preparada por el propietario. La respuesta browser_approved incluye solo el ticket, no credenciales. El origen y ventana siguen protegidos por las capacidades de Tauri y el esquema rechaza campos desconocidos.

La interfaz añade una casilla sin marcar y Autorizar entrega única. No permite aprobar sin consentimiento, consume su referencia local al enviar, distingue autorización de entrega y limpia la aprobación al cambiar selección, actualizar, cerrar o bloquear. Durante la aprobación bloquea cambios de cuenta/consentimiento. Si falla la confirmación intenta cancelar en Rust; si no puede confirmar la cancelación pide bloquear la bóveda.

Se corrigió además el estado del canal: paired_bridge/true identifica el modo compartido y paired_diagnostic/false el modo de metadatos. El host y JavaScript validan esas parejas exactas. La consulta de estado nunca autoriza una cuenta.

Pruebas efectivas:
- Rojo IPC: el puente anterior cerraba fetch_fill sin respuesta, work/aprobacion-ipc-red.log. Rojo gráfico por controles ausentes, work/aprobacion-ui-red.log. Rojo JS por estado compartido no reconocido, work/estado-bridge-js-red.log.
- 18 pruebas Tauri aprobadas, work/aprobacion-ipc-green.log. El caso nuevo inicia el puente por IPC, crea solicitud por TLS real, prepara/cancela, rechaza confirmación falsa y origen externo, recibe estado pendiente, aprueba por IPC y recoge una credencial ficticia por TLS una vez. Verifica que la respuesta IPC no contiene contraseña y que la segunda recogida se rechaza. Runtime de ventana Tauri simulado; red y motor reales.
- 22 pruebas Rust relacionadas aprobadas: 5 host, 8 TLS, 9 Session, work/approbation-estado-final.log. La nueva prueba de revocación confirma que después de aprobar no libera tras cancelar revisión, cancelar solicitud, parar puente, bloquear, suspender o caducar. También se ejecutó previamente work/aprobacion-revocacion.log.
- 23 pruebas Node aprobadas, work/aprobacion-estado-js.log; renderer del popup Edge aprobado con APIs simuladas, work/aprobacion-estado-popup.log.
- Suite gráfica del escritorio Edge aprobada con IPC simulado, work/aprobacion-ui-green.log: consentimiento obligatorio, fallo/reintento, autorización ligada a revisión, limpieza al cambiar selección y casos anteriores.
- node --check y Clippy del workspace con todos los targets/features y -D warnings aprobados. La compilación de pruebas Tauri conserva la advertencia conocida del enlazador GNU sobre manifiestos .rsrc. No se midió cobertura agregada.
- Mapa local Graphify sin LLM: 1480 nodos, 2914 relaciones, 78 comunidades.

Total: 63 casos automatizados aprobados entre Tauri, Rust relacionado y Node, además de las dos suites gráficas; no equivale a una prueba completa instalada en Opera/GX.

Pendiente: fetch_fill en el host con validación y buffers sensibles, recogida desde la extensión con revalidación y relleno de un solo uso, prueba en navegadores reales y paquete nuevo. No se generó EXE/ZIP actualizado en este incremento: los paquetes anteriores no contienen la casilla ni los nuevos estados del puente. Beta incompleta, solo datos ficticios.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
