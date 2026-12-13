# C11: formulario de respaldo y recuperación

Fecha: 2026-12-13. Codex. T10 sigue abierto hasta el recorrido completo con ventana Tauri y selectores nativos.

Se añadió `apps/tauri/tests/test_recovery_renderer.py`, ejecutado en Microsoft Edge real sin interfaz visible, con frases ficticias e IPC simulado. No cambia código de producción ni el cifrado.

## Comprobaciones del navegador

Para exportar un respaldo con sesión abierta y restaurar desde la pantalla bloqueada, por separado:

- Las frases repetidas distintas muestran el aviso accesible del diálogo y no envían solicitudes de respaldo/restauración al IPC.
- Cerrar y reabrir limpia aviso y frase; el campo vuelve a tipo password.
- Las frases coincidentes envían la operación correcta; la respuesta de cancelación simulada cierra el diálogo.
- Incluso después de activar Mostrar frases, el siguiente diálogo abre vacío y oculto.
- No se produjeron errores JavaScript en el recorrido final.

Resultado final: PASS. Registro local `work/C11-renderer.log`. Comando: establecer PYTHONPATH a `work/tauri-render-tests` y ejecutar el Python local sobre el nuevo archivo de pruebas. Se reutilizaron Playwright y Edge existentes, sin instalar dependencias.

La inspección inicial de HTML sugirió que faltaba el aviso de error. La lectura completa de app.js mostró que se añade al diálogo durante el arranque; no había ese defecto. Los primeros intentos de la prueba usaban selectores y estado de pantalla incorrectos; se corrigió el arnés. No se presenta ese fallo del arnés como una regresión del producto ni como un ciclo RED/GREEN de código de producción.

## Motor y alcance

La prueba existente `recovery_uses_independent_phrase_and_adopts_only_verified_new_file`, en `crates/desktop-session/tests/session.rs`, verifica con el motor real: frase independiente, rechazo de frase errónea, no sustitución de destino existente, rechazo de copia alterada, restauración en destino nuevo y reapertura con la nueva frase maestra. Su nueva ejecución y salida se conservan en `work/C11-recovery-engine.log`.

Resultado de esa ejecución dirigida: **1 aprobada, 0 fallos, 0 omitidas, 13 filtradas**, 46,37 s de prueba; compilación previa 20,53 s. Comando Cargo: `test --locked --manifest-path outputs/EYRAX/Cargo.toml -p eyrax-desktop-session --test session recovery_uses_independent_phrase_and_adopts_only_verified_new_file -- --exact`. No se repitió la batería completa.

Mapa Graphify v9 actualizado: 2677 nodos, 5891 aristas y 137 comunidades. [Grafo, informe y HTML en Drive privado](https://drive.google.com/drive/folders/17r9qn4vDA58dMwfHMcwsEZLrluam2qSn), cinco archivos cotejados por SHA-256, tamaño y permisos, conservando versiones anteriores. Extracción AST local, sin proveedor pagado.

La prueba de navegador usa IPC simulado: no abre los selectores nativos, no cifra archivos y no certifica el ejecutable instalado. La prueba Rust usa archivos y cifrado reales, pero no acredita por sí sola la unión con WebView2. Esas dos capas no equivalen a una prueba integrada. No se probaron USB físico ni cortes de alimentación. Próxima porción: completar el recorrido Tauri sobre datos ficticios y destino aislado, conservando los originales.
