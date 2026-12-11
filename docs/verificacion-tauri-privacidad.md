# Privacidad de copias compartidas · 2026-11-19

Corrección implementada en solitario, continuando el bloqueo por inactividad. El objetivo completo de la beta sigue abierto.

## Cambio

Una copia compartida abierta sin bóveda ya no queda excluida del plazo de aproximadamente cinco minutos. Al vencer, Rust mantiene un indicador de privacidad vencida y rechaza las operaciones normales hasta que la interfaz limpie la vista y confirme recepción. Consultar el estado repite el aviso: perder una respuesta no elimina el vencimiento. Confirmar recepción no desbloquea ninguna bóveda.

La interfaz cierra el modal, borra contraseña, título, usuario y URL compartidos mediante el cierre existente, limpia los inputs y vuelve a Abrir bóveda. No ofrece reanudar ni descartar una sesión inexistente. Para consultar otra vez la copia hay que elegir el archivo e introducir el código. Las interacciones dentro de un modal también comunican actividad con frecuencia limitada.

La suspensión de una bóveda conserva su flujo independiente con snapshot cifrado y frase maestra. Las consultas de estado no renuevan el plazo. Se reutilizó el temporizador existente sin dependencias nuevas ni cambios criptográficos.

## Pruebas efectivamente realizadas

| Comprobación | Resultado |
| --- | --- |
| Nueva prueba antes de implementar | Falló por ausencia del método de vencimiento de privacidad |
| `cargo test --locked -p eyrax-desktop-session idle_` | 2 pasadas: vencimiento sin bóveda, indicador y reanudación imposible; regresión de suspensión cifrada con cambios pendientes |
| `cargo test --locked --manifest-path apps/tauri/src-tauri/Cargo.toml` | 10 pasadas con MockRuntime; el aviso se repite hasta confirmación, después devuelve Ready; reanudar sin bóveda falla |
| Peticiones sin parámetros | Incluyen acknowledge_privacy; se rechazan campos extra como rutas y contraseñas |
| Clippy workspace con todos los targets/features y `-D warnings` | Pasó |
| Clippy Tauri con todos los targets y `-D warnings` | Pasó |
| Formato Rust en ambos manifiestos | Ejecutado |
| Renderer Edge con IPC simulado | Pasó. Cierre automático de copia compartida, limpieza de secreto/metadatos, controles correctos y fallo de la primera confirmación IPC seguido de reintento exitoso |
| `node --check apps/tauri/ui/app.js` | Pasó |
| Compilación GNU | Pasó con advertencia conocida `.rsrc merge failure: multiple non-default manifests` |
| Graphify local code-only, backend none | 1050 nodos, 1986 relaciones, 57 comunidades |

El ZIP fue extraído en una carpeta temporal nueva y arrancó con título `EYRAX Password Studio · Pruebas`; se solicitó cierre normal. Esto demuestra arranque de proceso/ventana, no el recorrido completo del temporizador en WebView2.

No se repitió toda la suite del motor ni PostgreSQL: el cambio afecta sesión, despacho y renderizador. No se midió cobertura ni se realizó una auditoría externa de seguridad o de dependencias nueva. La captura `apps/tauri/design/renderer-privacidad-edge.png` usa IPC simulado.

## Entrega

`../../EYRAX-tauri-privacidad-gnu-windows-x64.zip`. Extraer todos sus archivos juntos y ejecutar `EYRAX-Tauri.exe`.

SHA-256: `D3DBFAB7DD6C974FBE55447DF31B00EA791FAC3EAFA4F983D54D3139DE5218F1`.

## Pendiente

Esperar el plazo real en WebView2, probar selectores y mutex ocupado, integrar bloqueo/suspensión de Windows y compilar con MSVC. La limpieza depende de la ejecución del renderizador y no garantiza borrado de copias administradas ni protege de malware o volcados de memoria. Graphify omite SQL por falta de tree_sitter_sql y documentos/imágenes por code-only.

Próximo trabajo funcional: sincronización e invitaciones en Tauri. Continúan pendientes Android, passkeys, extensión Opera/GX, identidad de producción y dispositivos físicos. Usar únicamente datos ficticios mientras se completa y revisa la beta.
