# Respaldos y recuperación desde Tauri

Paquete: `EYRAX-tauri-respaldos-gnu-windows-x64.zip`.
SHA-256: `2150AFFBBDCF5D67580379B2C293262C04564FDEAA57A29EDE1F4FAFA960FB11`.

## Cambio

Tauri incorpora exportación con frase independiente, verificación de autenticidad sin adoptar el archivo y restauración con frase maestra nueva. Los selectores de archivos están en Rust. La petición IPC no admite rutas suministradas por el frontend. Restaurar requiere una sesión bloqueada y un archivo de destino nuevo; la copia solo se adopta después de abrirla correctamente con la frase maestra nueva. Se reutilizan las operaciones criptográficas y la publicación sin sobrescritura del motor existente.

Exportar incluye los cambios actuales, conserva la revisión y no elimina la indicación de cambios sin guardar de la bóveda. Verificar no cambia la sesión. Una frase incorrecta, un archivo alterado o un destino existente producen un error y no sustituyen la sesión ni sobrescriben el destino.

| Antes | Después | Motivo |
| --- | --- | --- |
| Respaldo solo en WinForms | Exportar y verificar en Tauri; restaurar desde estado bloqueado | Continuar la migración del cliente |
| Sin repetición de frase | Confirmación de recuperación al exportar y de frase maestra al restaurar | Detectar errores de escritura antes de iniciar |
| Frases siempre ocultas | Mostrar frases opcional; volver a ocultar y limpiar al finalizar | Revisar escritura sin mantener secretos visibles |
| Estado solo detrás del modal | Procesando y aria-busy dentro del diálogo | Comunicar la operación en curso |

Las solicitudes Rust con frases usan ZeroizeOnDrop. Se limpian los campos del formulario al enviar, cancelar o cerrar; no se garantiza borrado de copias de texto administradas dentro de JavaScript/WebView.

## Pruebas realizadas

- Primero se escribió la prueba de recuperación; falló por ausencia de los métodos del puente.
- Cuatro pruebas del puente: pasadas. La nueva prueba usa archivos cifrados reales con frases ficticias, comprueba exportación, verificación, frase errónea, archivo alterado, destino existente, bloqueo previo, restauración, reapertura con frase nueva y rechazo de la frase de recuperación al abrir la copia restaurada. El grupo tardó 60,39 segundos en compilación de desarrollo.
- Dos pruebas del paquete Tauri: pasadas mediante MockRuntime y handler registrado. Se mantienen las comprobaciones de origen/ventana, solicitudes estrictas y operaciones de organización. Se agregaron rechazo de restauración con sesión abierta y de una ruta extra en la petición de respaldo. No se ejercitaron los selectores nativos.
- Clippy del workspace con todos los objetivos/funciones y del paquete Tauri con todos los objetivos, advertencias como errores: código 0. Formato Rust y sintaxis JavaScript: comprobados.
- Renderizador Edge/Playwright con IPC simulado: pasado. Incluye frases que no coinciden al exportar y restaurar, visibilidad y nueva ocultación, limpieza de campos, rechazo de verificación, éxito, preservación de cambios pendientes tras exportar y restauración a la vista abierta. También pasaron las regresiones existentes del renderizador.
- Captura `apps/tauri/design/renderer-respaldos-edge.png` inspeccionada visualmente; representa IPC simulado, no una bóveda nativa real.
- Compilación GNU de desarrollo: código 0. Persiste la advertencia de manifiestos `.rsrc merge failure: multiple non-default manifests`; falta distribución MSVC.
- ZIP extraído en carpeta nueva, ejecutable junto a WebView2Loader.dll: proceso vivo y ventana «EYRAX Password Studio · Pruebas» tras tres segundos; cierre normal solicitado. Esto demuestra arranque, no el recorrido de recuperación en WebView2.
- Graphify local sin LLM actualizado: 972 nodos, 1825 relaciones. SQL sigue sin símbolos por ausencia de tree_sitter_sql.

## Pendiente

Recorrido completo con selectores nativos, USB físico y retirada durante escritura, restauración en otro equipo, cobertura global y revisión de dependencias gráficas. No se repitió la API/PostgreSQL. Tauri todavía necesita sincronización, historial, TOTP, importación y compartición gráfica; el resto del alcance sigue en estado-beta.md. Utilizar datos ficticios.
