# Comparación de copias · 2026-11-19

Incremento realizado en solitario con Ponytail, ECC, seguridad, UI/UX Pro Max, Emil y Graphify. La resolución manual sigue pendiente.

Comparar copia autentica un archivo cifrado con la frase introducida y exige checkpoints del mismo UUID de bóveda remota. Alinea registros activos y papelera por ID y devuelve metadatos y señales de contenido/contraseña distintos. La igualdad estructural incluye historial, TOTP y reglas guardadas sin devolver sus valores. Se añadieron derivaciones PartialEq/Eq; no cambió el formato ni el cifrado.

El método recibe &self: conserva bóveda, cambios pendientes y propuesta. No adopta la copia ni consulta la red. Los IDs pueden coincidir entre ramas sin identificar necesariamente la misma cuenta. El informe muestra revisiones/checkpoints y advierte de cambios posteriores al checkpoint de la copia; no certifica que sea la revisión actual del servidor.

La ruta procede de un selector nativo. La frase se limpia al enviar; resultados y formulario se limpian al cerrar. Los metadatos usan textContent. No hay botones para aplicar, importar o revelar secretos.

## Pruebas realizadas

| Comprobación | Resultado |
| --- | --- |
| Prueba previa a implementar compare_snapshot | Falló por método inexistente |
| Prueba de requisito de sesión | 1 pasada: bloqueada/sin checkpoint, estado conservado |
| Prueba comparison con archivos cifrados | 1 pasada: dos ramas, entradas exclusivas, papelera, contraseña distinta, diferencia solo en TOTP, igualdad, frase incorrecta y UUID distinto. JSON sin secretos; Summary, propuesta y archivo conservados |
| Pruebas TOTP | 5 pasadas, incluidos vectores RFC 6238 |
| Tauri MockRuntime | 15 pasadas; ruta inyectada y falta de checkpoint rechazadas sin mutación |
| Renderer Edge, IPC simulado | Pasó: error/cancelación, limpieza, foco, estados, HTML como texto, ausencia de aplicación y resultados limpiados |
| Vista compacta/paisaje con movimiento reducido | Pasó en 375×812 y 812×375; diálogo sin desbordamiento interno. Ancho de página con tolerancia de 1 px: la comprobación exacta inicial detectó 376 frente a 375 px |
| node --check | Pasó |
| Clippy de ambos manifiestos, todos los targets, -D warnings | Pasó; workspace también con all-features |
| Formato Rust | Ejecutado |
| Compilación GNU | Pasó con advertencia conocida .rsrc merge failure: multiple non-default manifests |
| Features de producción Tauri | Sin sync-local-test |
| Graphify code-only, backend none | 1127 nodos, 2157 relaciones, 54 comunidades |

Son 22 pruebas Rust distintas. No se repitieron la suite completa del workspace ni ASP.NET/PostgreSQL. No se midió cobertura ni se realizó una auditoría externa nueva. Las pruebas del puente usan archivos cifrados reales con datos ficticios; el renderer simula IPC.

UI/UX Pro Max: consulta keyboard focus modal desktop --domain ux, con resultados pertinentes sobre foco visible y no oculto; revisión de sus reglas y del formato Antes/Después de Emil en design/criterios.md. No certifica lectores de pantalla, tema oscuro o texto de sistema ampliado. La ventana Windows tiene mínimo 780 px; 375 px es solo una prueba del renderer. Capturas: renderer-comparacion-edge.png y renderer-comparacion-compacta-edge.png.

## Entrega

../../EYRAX-tauri-comparacion-gnu-windows-x64.zip. Extraer los tres archivos juntos y ejecutar EYRAX-Tauri.exe.

SHA-256: 55A65F70173D45C20DCDD535E33A193190A82DAFF8D6910EDA9DFA5DD3C2F285.

La conexión con las herramientas se interrumpió al registrar el informe; el ZIP estaba creado, pero la salida final del primer arranque no pudo recuperarse. Tras recuperar la conexión se verificó el hash, se extrajo el ZIP en una carpeta nueva y el arranque pasó con título EYRAX Password Studio · Pruebas; se solicitó cierre normal. Esto comprueba proceso/ventana, no el recorrido completo con selectores.

Pendientes: aplicación manual validada de resoluciones, invitaciones, recorrido WebView2 con selectores, MSVC, cancelación, equipos físicos, Android, passkeys, extensión Opera/GX e identidad de producción. No se contactó producción ni se garantiza borrado de copias administradas en WebView. Graphify omite documentos/imágenes por code-only y SQL por tree_sitter_sql ausente. Usar datos ficticios.
