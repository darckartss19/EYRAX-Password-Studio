# Autorrelleno experimental v0.6.0

21 de noviembre de 2026.

collection.mjs conecta fetchFillRequest con la entrega al formulario. Mantiene el contexto original del ticket, verifica documento y firma de formulario antes/después de recoger, pide foco en la ventana original y llama a fillLogin, que revalida documento/foco y ejecuta los controles de forms.mjs antes de escribir. Solo pasa usuario/contraseña a la función de escritura. Limpia las referencias recibidas en todos los recorridos de entrega; no garantiza borrado físico de memoria.

La ventana persistente incorpora Recoger y rellenar en el sitio. Conserva el ticket y su plazo originales, bloquea una revisión nueva mientras haya solicitud, no enfoca ni escribe cuando sigue pendiente de aprobación y, tras error incierto, impide repetir recogida con ese ticket. Permite cancelarlo. No muestra la contraseña ni envía el formulario. Las solicitudes se inician desde la ventana persistente para evitar perderlas al cerrar el popup.

| Before | After | Why |
| --- | --- | --- |
| Transporte y escritura separados | Recogida aprobada seguida de revalidación y entrega | Conectar el flujo completo de la extensión |
| Ticket sin contexto conservado | Contexto y plazo originales asociados al ticket | No prolongar o sustituir la revisión enviada |
| Reintento ambiguo tras fallo | Mensaje de resultado incierto y recogida bloqueada | Evitar repetir una entrega consumida |

Pruebas realizadas:
- Rojo por módulo ausente: work/recogida-relleno-red.log; rojo por botón ausente: work/relleno-popup-red.log.
- 30 pruebas Node aprobadas, work/recogida-relleno-green.log. Nuevas: entrega única, espera sin foco/escritura, plazo vencido, documento/formulario cambiados, revisión cerrada, navegación durante foco y error de escritura, con limpieza de referencias.
- Renderer del popup Edge aprobado con APIs simuladas, work/relleno-popup-green.log: espera/aprobación, botón real, foco dirigido, recogida/relleno, contraseña ausente de la interfaz, contexto cambiado sin escritura y bloqueo de repetición.
- DOM HTTPS real con módulos de colección y APIs adaptadas, work/recogida-dom.log: relleno y cero submits; cambios de acción tras recoger o durante el foco impiden escritura y limpian referencias. Host simulado en esa suite.
- Una integración Rust aprobada con Session y bóveda ficticia, TLS real, host EXE real, módulos JavaScript y DOM real de Edge, work/recogida-host-dom.log. APIs de navegador adaptadas. Verifica valores ficticios en campos, cero submits, referencias limpiadas, ticket consumido y ausencia de contraseña en salida del adaptador. Ejecutada con ID sintético, EYRAX_TEST_PYTHON apuntando al runtime Python de work y PYTHONPATH a work/tauri-render-tests; temporales de esa prueba en work/runtime-temp. Después se recompiló sin ID y se verificó denegación normal sin salida.
- Regresión de formularios Edge aprobada: mutaciones adversas, clobber y caducidad, work/relleno-dom-regresion.log.
- Suite gráfica Tauri con IPC simulado aprobada, work/relleno-tauri-renderer.log. node --check y Clippy del workspace con todos los targets/features y -D warnings aprobados, work/relleno-clippy.log.
- Build del EXE actualizado aprobado con la advertencia GNU conocida sobre manifiestos .rsrc, work/relleno-tauri-build.log. Se arrancó el EXE preparado y cerró normalmente, sin abrir bóveda.
- Graphify local sin LLM: 1501 nodos, 2987 relaciones, 71 comunidades. Cobertura agregada no medida.

## Límites de evidencia

No se ha instalado/verificado la extensión en Opera/GX ni sus permisos reales. Una exploración adicional de foco entre pestañas headless fue inconcluyente: document.hasFocus seguía devolviendo true incluso al cambiar la pestaña del adaptador. No se contó como prueba aprobada ni se añadió a la suite; registro work/relleno-foco-dom-red.log. La comprobación de foco de windows.get está probada con APIs adaptadas, no certifica foco continuo real. No había Chrome DevTools MCP expuesto en la sesión; se usó Playwright/Edge con perfiles de prueba.

Las APIs adaptadas de scripting solicitan ISOLATED/documentIds y comprueban sus argumentos, pero eso no acredita permisos ni aislamiento de una extensión instalada. El sitio autorizado puede leer los datos rellenados y reaccionar a eventos. Un error después de escribir puede dejar resultado incierto; no hay reversión ni reintento automático. No hay garantía de borrado físico de JavaScript/TLS/SO. Solo datos ficticios.

## Entregables

- outputs/EYRAX-extension-autorrelleno-v0.6.0.zip: 11 archivos de producción/README; se comparó SHA256 de cada entrada con la fuente. SHA256 del ZIP: 86C1961DF6321D7A67D87385A01F50442A691439D680FE58975B0B241CA0D02D.
- outputs/EYRAX-tauri-autorrelleno-gnu-windows-x64.zip: EYRAX-Tauri.exe, WebView2Loader.dll, README y LEEME-PRUEBA.txt. SHA256: BD05F196C965538483995A768FA92F8EF84022C0AED80A4BDEE9993E12E71EAE. Requiere WebView2 Runtime; compilación GNU experimental.

Los dos ZIP están en outputs de la tarea, no dentro del repositorio outputs/EYRAX. No incluyen ni registran un host compilado para el ID del navegador del usuario. prepare-host.ps1 del monorepo requiere Rust/código fuente y prepara ese host por ID, sin registro automático. Ese paso y su validación real siguen pendientes, al igual que las demás fases de la beta (Android, passkeys y despliegue/autenticación de producción, entre otras). No es una beta completa.

Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
