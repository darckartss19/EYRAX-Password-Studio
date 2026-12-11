# Extensión: funciones de solicitud y cancelación

21 de noviembre de 2026.

native.mjs incorpora prepareFillRequest y cancelFillRequest. Valida el esquema de metadatos, origen HTTPS canónico, destino del mismo origen, identificadores, marco principal y campos distintos. Rechaza campos adicionales, incluidas aprobaciones y selección de entrada. Limita el mensaje UTF-8 completo a 16 KiB. Solo acepta respuestas con claves exactas y tipo/estado/versión esperados. Limpia la referencia al paquete en el objeto enviado tras éxito, fallo o timeout; JavaScript no garantiza borrar físicamente las copias en memoria.

Pruebas:
- Rojo: importación falló porque las funciones aún no existían (work/extension-demande-red.log).
- Verde: 18 pruebas Node aprobadas entre contexto, transporte nativo y entrega DOM (work/extension-demande-green.log).
- Integración explícita aprobada: funciones JavaScript reales -> API del navegador adaptada -> ejecutable del host real -> TLS mutuo -> servidor de Session. Incluye estado, solicitud y cancelación (work/extension-demande-proceso.log). Después se recompiló el host normal sin ID sintético.

El adaptador es solo de pruebas; no registra el host ni instala la extensión. No se probó en Opera/GX. No se midió cobertura agregada en este incremento. La ventana popup todavía no llama a estas funciones: sigue pendiente conectarla, aprobar explícitamente desde escritorio y completar la entrega de un solo uso con revalidación del documento. No hay nuevo ZIP ni beta completa.

Un timeout no acredita que el escritorio no haya recibido la solicitud. La bandeja conserva su caducidad y no admite que un reintento reemplace una solicitud pendiente.

Mapa actualizado localmente sin backend LLM. Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
