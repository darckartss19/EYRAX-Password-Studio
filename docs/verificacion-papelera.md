# Papelera cifrada — verificación local

Paquete: `EYRAX-beta-papelera-windows-x64.zip`.
SHA-256: `B442567FED1C44804BE392DB7880712DE037CB38C267D03587CA20CE918346D2`.

## Cambio

Quitar mueve la entrada completa a una colección cifrada dentro del mismo documento autenticado. Restaurar conserva el identificador y la ordenación. Cada operación incrementa la revisión e invalida propuestas pendientes. La papelera cuenta para el límite total de 128 entradas y queda excluida de la lista activa, auditoría y selección compartible. Se incluye en respaldos y operaciones cifradas de sincronización. No se añadieron dependencias ni se cambió el algoritmo criptográfico.

| Antes | Después | Motivo |
| --- | --- | --- |
| Quitar eliminaba la entrada de la revisión | Quitar la envía a la papelera cifrada | Permitir recuperación local |
| Sin interfaz de restauración | Papelera con selección explícita y Restaurar desactivado hasta seleccionar | Evitar restauraciones accidentales |

`purgar ID` exige `PURGAR` en consola. Elimina de la revisión abierta, sin prometer borrado de archivos anteriores, respaldos o copias remotas. Guardar sigue siendo necesario para persistir las operaciones. Los documentos antiguos sin papelera siguen abriendo; clientes antiguos rechazan los documentos con papelera mediante su validación estricta de campos.

## Resultados ejecutados

- Prueba escrita primero: falló por ausencia de `trash`, `restore_entry` y `purge_entry`.
- `cargo fmt` y `cargo clippy --locked --all-targets --all-features -- -D warnings`: código 0.
- `cargo test --locked`: 36 pruebas pasadas, 0 fallidas y 1 ignorada que requiere el arnés ASP.NET Core/PostgreSQL.
- Prueba adicional `payload_rejects_trash_duplicate_ids_disorder_and_future_ids`: pasada; rechaza identificadores repetidos entre colecciones, duplicados, desorden y revisiones futuras. Comprueba también documentos sin el campo nuevo.
- Pruebas nuevas del motor: persistencia cifrada y restauración sin reutilizar IDs, rechazo de propuestas obsoletas, purga explícita, límite conjunto, recuperación con frase independiente y transferencia cifrada a otra instancia de Vault.
- Compilación optimizada de los seis ejecutables Windows x64: código 0.
- `test-add-login-dialog.ps1` ejecutado sobre el ZIP extraído mediante Windows PowerShell STA: código 0. Ejercita formulario real de papelera, selección y restauración, guardado y reapertura, más las regresiones existentes de generador, recuperación, importación, TOTP y auditoría.

El primer recorrido gráfico completo detectó una expectativa obsoleta en la prueba: después de guardar la restauración, seguía comparando la ruta anterior. Se actualizó la ruta esperada y el recorrido completo terminó correctamente.

Graphify actualizado localmente con `GRAPHIFY_BACKEND=none --code-only`: 833 nodos y 1608 relaciones. El mapa omite símbolos SQL por falta de `tree_sitter_sql` y no modela el script de prueba PowerShell.

## Límites de esta entrega

No se midió cobertura global ni se ejecutó el servidor PostgreSQL o dispositivos físicos. La transferencia nueva se verificó con el cifrado y aplicación de snapshots entre instancias locales. Historial por entrada, Tauri, Android, passkeys, extensión y demás pendientes de `estado-beta.md` siguen abiertos. Usar datos ficticios.
