# Reglas cifradas del generador por entrada

Paquete: `EYRAX-beta-reglas-windows-x64.zip`.
SHA-256: `6F69B014095A49E1DF231B23E8EE329F30A1CDB3FE0E6DDC279FA071DD939258`.

## Cambio

Cada entrada recuerda longitud (20–64) y admisión de guion/guion bajo al confirmar una contraseña generada. La configuración se guarda dentro de la entrada cifrada. Entradas antiguas sin reglas usan 28 caracteres y símbolos permitidos. Cancelar no altera contraseña ni reglas. Reemplazo manual y recuperación histórica conservan las reglas existentes. Un cambio que exceda el tamaño admitido revierte contraseña, historial, reglas y revisión.

| Antes | Después | Motivo |
| --- | --- | --- |
| El diálogo comenzaba siempre con 28 y símbolos | Precarga las reglas de la entrada seleccionada | Evitar repetir la configuración |
| Sin explicación de cuándo se recordaban | Texto indica que se guardan al confirmar la contraseña | Hacer explícito el efecto de confirmar y cancelar |

Las reglas viajan cifradas en respaldos, sincronización y papelera. La estructura compartida sigue limitada a título, usuario, URL y contraseña vigente. No hay dependencia nueva. Los clientes antiguos que desconozcan el campo rechazan el documento mediante su lectura estricta.

## Pruebas

Primero se escribió la prueba de persistencia y cancelación; falló por ausencia de `generator_policy`. La prueba pasó después de implementar.

- Formato Rust y Clippy con todas las funciones/objetivos y advertencias como errores: código 0.
- `cargo test --locked`: 41 pruebas pasadas, 0 fallidas, 1 ignorada que requiere el arnés API/PostgreSQL.
- Prueba del motor: aislamiento entre entradas, cancelación, persistencia y generación con reglas recordadas después de abrir el archivo.
- Prueba de límite de tamaño: conserva también las reglas previas al rechazar un cambio.
- Prueba de respaldo/transferencia: conserva reglas junto con historial y papelera mediante operaciones cifradas entre instancias locales.
- Compilación optimizada de seis ejecutables Windows x64: código 0.
- Prueba completa de formularios reales Windows sobre ZIP extraído: código 0. Comprueba valores precargados antes y después de confirmar, descarte y persistencia tras recuperación histórica y reapertura; también pasaron las regresiones existentes de bóveda, papelera, historial, respaldos, importación, TOTP y auditoría.
- Graphify local sin LLM actualizado: 845 nodos, 1645 relaciones. Sigue sin modelar SQL por ausencia de `tree_sitter_sql` ni símbolos del script PowerShell de prueba.

No se midió cobertura global ni se probó servidor de producción o dispositivos físicos. Las reglas disponibles no cubren caracteres personalizados, requisitos mínimos por clase, modo memorable ni generación en lotes. La beta mantiene los demás pendientes de `estado-beta.md`. Usar datos ficticios.
