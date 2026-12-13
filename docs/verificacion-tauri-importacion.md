# Importación local en Tauri · 2026-11-18

Incremento realizado en solitario. Prototipo para datos ficticios; la beta completa sigue pendiente.

## Cambio

El parser JSON existente pasó del binario CLI al módulo público `eyrax_vault::import`. CLI y Tauri reutilizan el mismo límite de 1 MiB, validaciones, tratamiento de TOTP y publicación sin sobrescritura. No se añadió una dependencia criptográfica ni se modificó el cifrado de la bóveda.

La interfaz solicita una frase maestra nueva repetida y abre selectores nativos para origen y destino. Importa a una bóveda independiente. El puente rechaza cambios sin guardar; ante error conserva la sesión actual. Solo adopta la copia después de guardarla y reabrirla. El JSON original no se modifica. El informe devuelve cantidades, sin credenciales. La importación no migra passkeys, carpetas, notas ni adjuntos. Los TOTP incompatibles se informan como pendientes de revisar.

## Resultados efectivamente obtenidos

| Comprobación | Resultado |
| --- | --- |
| Prueba inicial del puente antes de implementar | Falló por método `import_json` inexistente |
| `cargo test --locked -p eyrax-vault import::` | 2 pruebas pasadas: TOTP compatible/incompatible; JSON inválido, cifrado, vacío, parcial malformado, demasiado grande y clave pública rechazada sin publicar |
| `cargo test --locked -p eyrax-desktop-session import_is_atomic` | 1 pasada: sesión sucia, fallo, destino existente, adopción, nueva clave, origen y bóveda anterior conservados |
| Clippy workspace con todos los targets/features y `-D warnings` | Pasó |
| Clippy Tauri con todos los targets y `-D warnings` | Pasó |
| `cargo test --locked --manifest-path apps/tauri/src-tauri/Cargo.toml` | 8 pasadas con MockRuntime; incluye rechazo de rutas/JSON enviados desde frontend y sesión sucia antes de abrir selectores |
| `cargo build --locked --manifest-path apps/tauri/src-tauri/Cargo.toml` | Pasó con advertencia GNU indicada abajo |
| `node --check apps/tauri/ui/app.js` | Pasó |
| `tests/test_renderer.py` en Edge | Pasó; IPC simulado. Prueba repetición incorrecta, cancelación, error que conserva entrada, limpieza de campos, adopción e informe, además de los flujos gráficos previos |
| CLI compilada `eyrax-import` con JSON sintético y frase por stdin | 1 credencial importada, 0 omitidas; origen conservó su SHA-256 y se creó el archivo cifrado |
| ZIP extraído en carpeta temporal nueva | Arrancó y mostró título `EYRAX Password Studio · Pruebas`; cierre normal solicitado |
| Graphify local sin backend LLM | Actualizado: 1027 nodos, 1941 relaciones, 57 comunidades |

Formato Rust ejecutado en ambos manifiestos. No se midió cobertura global ni se repitieron la integración PostgreSQL ni la suite completa del motor. La captura `apps/tauri/design/renderer-importacion-edge.png` muestra el renderizador con IPC simulado; no demuestra una importación nativa.

## Artefacto

`../../EYRAX-tauri-importacion-gnu-windows-x64.zip`, con `EYRAX-Tauri.exe`, `WebView2Loader.dll` y guía README. Extraer los tres archivos juntos y ejecutar `EYRAX-Tauri.exe`.

SHA-256: `7DCC6C7B2748D5E876503830634E8E6D813DA81C87509CAA433E8B84E45A4E5F`.

## Límites y siguiente trabajo

El enlazador GNU emitió `.rsrc merge failure: multiple non-default manifests`; la compilación terminó y el arranque pasó, pero falta compilar y verificar con MSVC. Las pruebas del handler usan MockRuntime; los selectores y el recorrido completo WebView2 no se probaron de extremo a extremo. Los archivos de importación son sintéticos, no exportaciones obtenidas de una cuenta real. El texto JSON sin cifrar permanece en el origen; el borrado seguro y la eliminación de copias administradas en WebView no están garantizados.

Graphify no procesó SQL por ausencia de `tree_sitter_sql`; el modo code-only omite documentos e imágenes. No se añadieron servicios externos ni se enviaron credenciales.

Siguiente incremento: bloqueo automático del cliente Tauri y verificación de pérdida de foco/inactividad; posteriormente sincronización e invitaciones. Siguen pendientes Android, extensión Opera/GX, passkeys, identidad de producción y validación en dispositivos reales.
