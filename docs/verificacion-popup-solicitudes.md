# Popup: solicitud al escritorio

21 de noviembre de 2026.

Se conectaron Enviar solicitud al escritorio y Cancelar solicitud enviada a las funciones del transporte nativo. Antes de enviar se vuelve a inspeccionar el formulario en el documento exacto y se compara con el revisado. No se transmite expiresAt ni selección de entrada/aprobación. El paquete se vacía antes del contacto con el host. El ticket solo vive en memoria del popup; cerrar borra referencias y no acredita cancelar en el escritorio. La bandeja caduca por su propio reloj monotónico.

| Before | After | Why |
| --- | --- | --- |
| Solo comprobar puente | Enviar formulario revisado y cancelar por ticket | Conectar la extensión con la bandeja |
| Revisión previa aislada | Revalidación antes del envío | Rechazar navegación y formulario cambiado |
| Fallo genérico | Recepción/cancelación no confirmadas expresamente | No afirmar que una operación fallida no ocurrió |

Pruebas ejecutadas: roja por controles inexistentes, renderer Edge aprobado con APIs simuladas; 18 pruebas Node aprobadas; node --check del popup aprobado. Registros work/popup-solicitud-red.log, work/popup-solicitud-green.log, work/popup-solicitud-node.log. Casos: envío, cancelación, vaciado de paquete, esquema sin expiresAt, bloqueo de repetición, formulario desaparecido, host ausente y navegación antes del envío sin nueva llamada nativa. La prueba del renderer usa reloj controlado y datos ficticios. No demuestra una instalación en Opera/GX ni un recorrido gráfico completo contra Rust. Los módulos de transporte contra host y TLS reales fueron probados en el incremento anterior.

Graphify actualizado localmente sin LLM: 1429 nodos, 2804 relaciones, 76 comunidades. No se midió cobertura agregada ni se generó un ZIP/EXE nuevo.

Pendiente: vista persistente de extensión (el popup se cierra al cambiar al escritorio), aprobación del propietario, entrega de un solo uso y revalidación inmediata antes del relleno, empaquetado y pruebas reales de navegadores. La beta continúa incompleta.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
