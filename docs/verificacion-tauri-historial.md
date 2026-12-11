# Tauri: cambio manual e historial de contraseñas

Paquete: `EYRAX-tauri-historial-gnu-windows-x64.zip`.
SHA-256: `269D82DB5BE852430CBD3407645A0FA120BF2DD8F1AAFBA080FFEB56EE40B9BB`.

El puente y el handler registrado incorporan cambio manual, consulta de revisiones históricas y propuesta de recuperación. Se reutiliza el historial cifrado existente del motor, con límite de 20 contraseñas anteriores. No se agregaron dependencias ni algoritmos criptográficos.

La lista histórica contiene únicamente revisiones. Revisar una versión devuelve un secreto seleccionado explícitamente, oculto inicialmente en la interfaz. El cambio manual exige escribir la contraseña dos veces antes de previsualizar. Tanto recuperar como cambiar manualmente necesitan la casilla de cambio externo y Confirmar cambio. Descartar conserva contraseña e historial. Al confirmar, la contraseña sustituida pasa al historial; guardar sigue siendo necesario.

| Antes | Después | Motivo |
| --- | --- | --- |
| Sin cambio manual en Tauri | Contraseña repetida, propuesta oculta y aprobación | Evitar una actualización incidental |
| Sin consulta histórica en Tauri | Lista solo de revisiones y recuperación mediante propuesta | Separar consultar de modificar |
| Foco devuelto siempre a Generar | Vuelve a la acción que abrió la propuesta | Mantener continuidad de teclado |

## Verificación realizada

- La prueba del puente se escribió primero y falló por ausencia de los métodos nuevos.
- `cargo test --locked -p eyrax-desktop-session manual_and_historical`: una prueba pasada. Usa archivos cifrados reales con datos ficticios; comprueba cancelar y confirmar cambios manuales e históricos, revisión inexistente, bloqueo y persistencia tras guardar/abrir.
- `cargo test --locked --manifest-path apps/tauri/src-tauri/Cargo.toml`: tres pruebas pasadas. La nueva prueba envía peticiones serializadas al handler real mediante MockRuntime, comprueba ausencia de historia tras cancelar, respuesta histórica limitada a revisiones, previsualización sin alterar la vigente y recuperación confirmada. Se mantienen las pruebas de permisos, solicitudes estrictas y organización/papelera.
- Clippy del workspace con todos los objetivos/funciones y del paquete Tauri con todos los objetivos, advertencias como errores: código 0. Formato Rust y sintaxis JavaScript comprobados.
- Prueba del renderizador Edge con IPC simulado: pasada. Cubre contraseñas repetidas que no coinciden, limpieza, máscaras, cambio manual descartado y confirmado, lista histórica sin secretos, recuperación descartada y confirmada y devolución del foco. También pasaron los recorridos existentes del renderizador.
- Captura `apps/tauri/design/renderer-historial-edge.png` inspeccionada; representa IPC simulado.
- Compilación GNU de desarrollo: código 0, con la advertencia pendiente `.rsrc merge failure: multiple non-default manifests`.
- ZIP extraído en carpeta nueva: proceso vivo y ventana «EYRAX Password Studio · Pruebas» tras tres segundos; cierre normal solicitado. Incluye WebView2Loader.dll junto al ejecutable. Esta comprobación demuestra arranque, no el recorrido completo del historial en WebView2.
- Graphify local sin LLM actualizado: 981 nodos y 1843 relaciones. Los símbolos SQL siguen sin modelarse por falta de tree_sitter_sql.

## Límites

MockRuntime prueba el handler y la resolución de permisos, no el transporte de WebView2. Edge simula IPC. Queda pendiente el recorrido completo nativo con selectores, distribución MSVC y revisión de dependencias gráficas. No se midió cobertura global ni se repitieron todas las pruebas del motor, la API o dispositivos físicos en esta entrega. El resto del alcance continúa en estado-beta.md, incluidas sincronización, importación, TOTP y compartición gráfica Tauri, Android, extensión y passkeys. Usar datos ficticios.
