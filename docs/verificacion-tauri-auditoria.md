# Auditoría local en Tauri

Paquete: `EYRAX-tauri-auditoria-gnu-windows-x64.zip`.
SHA-256: `92908A329B39638C8AF1528D470154262AC5849E0F1FC2F2E8293159585C5F9B`.

## Implementación

El puente reutiliza la auditoría del motor para contraseñas con menos de 15 caracteres y reutilizadas. La comprobación de exposición lee el catálogo elegido mediante selector nativo y devuelve solo identificadores y motivos. No transmite datos a servicios externos, no devuelve contraseñas ni hashes y no modifica revisión o credenciales.

La interfaz distingue auditoría local de coincidencias en el catálogo. Un resultado vacío se limita a las comprobaciones realizadas. Seleccionar un hallazgo muestra los metadatos de la entrada y enfoca su título; no revela la contraseña ni aplica cambios. Los resultados se limpian al cerrar el diálogo. Un archivo inválido no publica resultados parciales.

| Antes | Después | Motivo |
| --- | --- | --- |
| Sin auditoría en Tauri | Hallazgos por identificador y motivo | Revisar sin revelar secretos |
| Sin siguiente acción desde resultados | Selección de entrada y foco en su título | Facilitar revisión antes de un cambio manual |
| Posible interpretación de ausencia como seguridad total | Mensaje limitado al alcance de las comprobaciones | Evitar garantías no demostradas |

## Ajuste del contrato IPC

Una prueba nueva demostró que las variantes de acción sin parámetros ignoraban campos extra, aunque el enum declarara deny_unknown_fields. Los campos ignorados no se usaban como rutas; el problema era la aceptación de mensajes fuera del contrato. Se cambiaron List, Save, Audit y AuditExposure a variantes de estructura vacía para rechazar esos campos. El formato de los mensajes válidos no cambia.

## Pruebas ejecutadas

- Se escribió primero la prueba del puente; falló por ausencia de la API de auditoría.
- Una prueba del puente pasó: contraseñas ficticias cortas y repetidas, catálogo real de prueba con SHA-1 conocido, ausencia de contraseña/hash en respuesta, revisión y catálogo sin cambios, fila inválida al final y rechazo con bóveda bloqueada.
- Seis pruebas del paquete Tauri pasaron mediante MockRuntime con handler real. Las nuevas comprueban DTO de hallazgos, revisión sin cambios, rechazo al bloquear y rechazo de rutas/credenciales extra en acciones sin parámetros. La prueba de contrato falló antes del ajuste y pasó después.
- Clippy del workspace con todos los objetivos/funciones y del paquete Tauri con todos los objetivos, advertencias como errores: código 0. Formato Rust y sintaxis JavaScript comprobados.
- Renderizador Edge con IPC simulado: prueba pasada para selección de hallazgo, foco, catálogo inválido, selector cancelado, ausencia de coincidencias, coincidencia y limpieza; también pasaron los recorridos anteriores del renderizador. Captura renderer-auditoria-edge.png inspeccionada visualmente.
- Compilación GNU de desarrollo: código 0; persiste la advertencia `.rsrc merge failure: multiple non-default manifests`. La distribución MSVC sigue pendiente.
- ZIP extraído en carpeta nueva: proceso vivo y ventana «EYRAX Password Studio · Pruebas» tras tres segundos; cierre normal solicitado. El ejecutable se distribuye junto a WebView2Loader.dll. Demuestra arranque, no el recorrido de auditoría completo dentro de WebView2.
- Graphify local sin LLM: 1007 nodos y 1900 relaciones. SQL sigue sin símbolos por faltar tree_sitter_sql.

## Límites

Las pruebas de handler usan MockRuntime, las de Edge simulan IPC y los selectores nativos no se ejercitaron de extremo a extremo. No se midió cobertura global ni rendimiento con un catálogo completo en esta entrega. Los catálogos grandes todavía no permiten cancelar el análisis en curso y mantienen ocupada la sesión hasta terminar. No se repitieron la API/PostgreSQL ni dispositivos físicos. Continúan pendientes las funciones indicadas en estado-beta.md. Utilizar datos ficticios.
