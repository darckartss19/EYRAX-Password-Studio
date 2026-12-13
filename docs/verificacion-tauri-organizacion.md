# Tauri: edición, organización y papelera

Paquete: `EYRAX-tauri-organizacion-gnu-windows-x64.zip`.
SHA-256: `8E7663D680A09B5D211F65B34E83A6BDD5A1D18713DAA93BC74A46D19ECA2F25`.

## Implementación

El puente de sesión y el comando registrado de Tauri permiten editar título/usuario/URL, mover entre categoría/grupo/subgrupo, enviar a papelera cifrada y restaurar. Cada operación correcta marca cambios pendientes e invalida propuestas anteriores. El motor conserva contraseña, identificador y demás datos de la entrada. Un movimiento inválido no modifica la revisión. La lista de papelera contiene solo identificador y título, sin contraseñas.

La interfaz incorpora formularios precargados, cancelación, confirmación para quitar, papelera con restauración, búsqueda por organización y errores visibles dentro del diálogo activo. Cancelar un selector nativo vuelve a mostrar el estado anterior en vez de mantener «Procesando…».

| Antes | Después | Motivo |
| --- | --- | --- |
| Datos de la entrada sin edición | Editar datos conserva la contraseña | Corregir metadatos sin rotar el secreto |
| Organización solo visible | Formulario separado de categoría/grupo/subgrupo | Mantener clara la ubicación y sus límites de permiso |
| Sin papelera en Tauri | Quitar con confirmación y restaurar desde papelera | Recuperación reversible |
| Errores detrás del modal | Mensaje con role=alert dentro del diálogo activo | Permitir corregir y reintentar |

## Pruebas ejecutadas

- Se escribió primero la prueba de sesión; falló por ausencia de edición, movimiento, retirada, restauración y resumen de papelera.
- Tres pruebas del puente Rust: pasadas. Usan archivos cifrados reales y datos ficticios. Cubren también guardado/reapertura, frase incorrecta, bloqueo, sobrescritura rechazada, propuestas y conservación del secreto.
- Dos pruebas del paquete Tauri: pasadas con `cargo test --offline --manifest-path apps/tauri/src-tauri/Cargo.toml`. Después se mantuvo Cargo.lock actualizado para ejecuciones `--locked`.
  - Una envía peticiones serializadas a `dispatch` mediante `get_ipc_response` de Tauri, con el handler registrado, configuración/capabilities reales y MockRuntime. Edita, mueve, quita, restaura, revela explícitamente y bloquea. Las listas no incluyen la contraseña.
  - La otra verifica que el mismo handler sea inaccesible desde un origen remoto y una ventana sin autorización, y rechaza campos extra y acciones desconocidas.
- Clippy del workspace con todos los objetivos/funciones y del paquete Tauri con todos los objetivos, advertencias como errores: código 0. Formato Rust y sintaxis JavaScript comprobados.
- Prueba Edge/Playwright del renderizador con IPC simulado: pasada. Incluye texto HTML inerte, cancelar edición y retirada, edición, errores en formulario, organización, búsqueda sin contraseñas, papelera/restauración, máscaras, propuestas, bloqueo y guardado. Captura inspeccionada: `apps/tauri/design/renderer-organizacion-edge.png`.
- Compilación GNU de desarrollo: código 0; persiste la advertencia del enlazador `.rsrc merge failure: multiple non-default manifests`.
- ZIP extraído en carpeta nueva: proceso vivo y ventana «EYRAX Password Studio · Pruebas» tras tres segundos; se solicitó el cierre normal. El ZIP incluye WebView2Loader.dll junto al ejecutable.
- Graphify actualizado localmente sin LLM: 961 nodos y 1809 relaciones. Los símbolos SQL siguen sin modelarse por faltar tree_sitter_sql; esquemas y permisos generados están excluidos por las reglas del repositorio.

## Alcance de la evidencia

Las pruebas de IPC usan el manejador y las comprobaciones de permisos de Tauri, pero el runtime de ventana es simulado. La prueba de Edge también simula IPC. El arranque normal comprueba proceso/ventana, no un recorrido completo dentro de WebView2. Ninguna de estas pruebas demuestra que los selectores nativos se hayan ejercitado de extremo a extremo.

No se midió cobertura global, no se repitió la API/PostgreSQL ni se verificaron dispositivos físicos. El cliente Tauri sigue sin respaldo independiente, sincronización, historial, TOTP, importación y compartición gráfica. Falta compilación/distribución MSVC y revisión de dependencias gráficas. Utilizar únicamente datos ficticios.
