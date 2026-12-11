# Resolución manual de conflictos — 2026-11-19

Entrega experimental, exclusivamente con datos ficticios. Trabajo realizado en solitario. No completa la beta ni constituye una auditoría externa.

## Comportamiento implementado

Preparar resolución autentica una copia cifrada y mantiene la instantánea revisada en Rust. Cada ID permite elegir la entrada local, la copia, ambas con IDs distintos u omitirla del resultado. Se conserva la entrada completa: historial, TOTP, reglas y estado de papelera. Las contraseñas nuevas o distintas seleccionadas de entradas activas de la copia requieren confirmación explícita de que ya se cambiaron o verificaron en el sitio. No se modifica ningún sitio externo.

La revisión está vinculada a sesión, revisión local y checkpoint. Cambiar una elección invalida la aprobación global. Cancelar, bloquear o suspender descarta el plan; editar la bóveda vuelve obsoleta la revisión. Los controles se congelan durante la aplicación y permiten reintentar tras cancelar un selector o fallar la escritura.

Se escribe primero un respaldo de la bóveda local, después un resultado nuevo, ambos con la frase maestra local. Solo se adopta el resultado cuando ambas escrituras tienen éxito. Un respaldo ya escrito se conserva si falla el segundo archivo. El respaldo no contiene entradas exclusivas de la copia: conservar también sus archivos originales. Ningún archivo existente se sobrescribe. El resultado queda pendiente de envío explícito al servicio.

## Verificación efectuada

| Comprobación | Resultado |
| --- | --- |
| Suite completa Rust del workspace, ejecución serial | 70 correctas, 0 fallidas, 1 omitida por integración ASP.NET/PostgreSQL externa |
| Pruebas nuevas del motor de resolución | 4 correctas, incluidas en las 70 |
| Pruebas de comparación y resolución del puente | 3 correctas, incluidas en las 70 |
| Manejador nativo Tauri | 16 correctas; MockRuntime, sin selectores reales |
| Clippy workspace y Tauri | Sin errores con `-D warnings` |
| Renderizador Edge | PASS con IPC simulado: aprobaciones, cancelación, error, reintento y controles congelados |
| JavaScript | `node --check` correcto |
| Compilación GNU de escritorio | Correcta; advertencia del enlazador sobre múltiples manifiestos `.rsrc` |
| Árbol de features distribuido | Sin `sync-local-test` |
| ZIP extraído y ejecutado | Ventana «EYRAX Password Studio · Pruebas», cierre normal correcto |
| Graphify local, sin LLM | 1174 nodos, 2277 relaciones, 57 comunidades; SQL omitido por faltar `tree_sitter_sql` |

Registro de la suite: `../../../work/resolution-workspace-tests.log`, relativo a este documento. No se midió cobertura.

Las pruebas del motor verifican elecciones incompletas/duplicadas, aprobación ausente, revisión obsoleta, claves maestras distintas, colisiones de ID, conservación de historial/TOTP, papelera, límite de 128 entradas, copia atrasada/editada y preparación del envío posterior. Las del puente verifican respaldo, fallos sin adopción, invalidación del plan y uso de la copia autenticada retenida aunque el archivo cambie después de revisarlo.

## Reproducción

Desde la raíz del monorepo, con Rust y GNU configurados:

```powershell
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace -- --test-threads=1
cargo test --locked --manifest-path apps/tauri/src-tauri/Cargo.toml
cargo build --locked --manifest-path apps/tauri/src-tauri/Cargo.toml
node --check apps/tauri/ui/app.js
```

El renderizador requiere Python, Playwright y Edge; ejecutar `apps/tauri/tests/test_renderer.py` con esas dependencias. Sus respuestas IPC son simuladas y no acreditan cifrado ni selectores nativos.

## Entregable y límites

Archivo: `../../EYRAX-tauri-resolucion-gnu-windows-x64.zip`.

SHA256: `8C91621E9BCDB23E8B8397078D9F793E588136E6A57312A97B5ACDBF80493E19`.

Los checkpoints son metadatos: no prueban por sí solos origen o vigencia remota. Usar una copia descargada del servicio esperado. El servidor puede avanzar después y rechazar el envío con conflicto; conservar archivos y repetir la revisión. La copia descifrada y sus claves permanecen en Rust durante la revisión; no se garantiza borrado del heap de JavaScript. No se cambió el formato criptográfico de la bóveda.

Pendiente: recorrido completo con API y selectores WebView2 reales, dos equipos físicos, cancelación de operaciones en curso y compilación MSVC. También siguen pendientes Android, extensión Opera/Opera GX, passkeys e identidad de producción. El arranque verificado solo acredita proceso y ventana, no el recorrido gráfico completo.
