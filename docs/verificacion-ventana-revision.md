# Ventana de revisión persistente — extensión v0.5.0

21 de noviembre de 2026.

Abrir ventana de revisión captura y valida primero la pestaña de origen y abre una ventana de extensión mediante windows.create. Su dirección contiene solo IDs de pestaña/ventana. El modo persistente consulta la pestaña seleccionada de esa ventana explícita, sin confundirla con la ventana de extensión. Rechaza referencias incompletas/duplicadas/adicionales y cambios de pestaña, ventana, documento, origen o plazo. Requiere revisión explícita antes de enviar; no transfiere el paquete privado entre ventanas ni lo persiste.

La primitiva de entrega, aún sin conexión al flujo de aprobación, exige foco en la ventana del sitio para contextos persistentes. Una prueba previa demostró que faltaba esa comprobación; la corrección rechaza la entrega sin foco y limpia la credencial ficticia.

| Before | After | Why |
| --- | --- | --- |
| Popup se cierra al cambiar al escritorio | Ventana de extensión separada | Conservar temporalmente la revisión |
| currentWindow siempre | Ventana original explícita y validada | Evitar revisar la propia ventana de extensión |
| Entrega sin control adicional de foco | Se exige foco del sitio en modo persistente | Evitar relleno en una ventana sin foco |

Pruebas efectivas:
- Rojo por módulo inexistente: work/ventana-revision-red.log.
- Rojo de foco: work/ventana-revision-foco-red.log.
- 22 pruebas Node aprobadas: contexto, transporte, entrega y ventana (work/ventana-revision-green.log).
- Renderer Edge aprobado con APIs simuladas: lanzamiento, IDs de origen, consulta dirigida, envío, conservación de ticket ante blur y rechazo de referencia incompleta, además de los casos anteriores (work/ventana-revision-renderer.log).
- node --check del popup aprobado. Captura revisada: extensions/browser/ventana-revision-edge.png. No se midió cobertura agregada.
- Graphify local sin LLM: 1439 nodos, 2826 relaciones, 74 comunidades.

Fuentes oficiales consultadas: https://developer.chrome.com/docs/extensions/reference/api/windows y https://developer.chrome.com/docs/extensions/develop/concepts/activeTab . La ventana actual de la API es la que contiene el código; no necesariamente la que tiene foco. activeTab da acceso temporal tras el gesto explícito y lo revoca al navegar a otro origen/cerrar. No se añadieron permisos al manifest. La compatibilidad específica de Opera/GX no está demostrada por estas fuentes ni por las simulaciones.

Entregable: EYRAX-extension-solicitudes-v0.5.0.zip en outputs de la tarea. SHA256 D927382E2A122EF4A6102214E86CE4979593A5287F19BEE0A14AB8E81B224ED4. Diez archivos: manifest, HTML/CSS, seis módulos y README. Sin datos de pruebas, paquete privado, host EXE ni escritorio. Se inspeccionó el índice del ZIP.

Pendiente: instalación efectiva y prueba de foco/permisos en Opera/GX, aprobación del propietario, entrega de un solo uso con verificación inmediata del documento, actualización del ejecutable de escritorio/host y restantes fases de la beta. No se ha probado una ventana de extensión instalada real: el renderer usa HTTP local y APIs simuladas. La beta sigue incompleta.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
