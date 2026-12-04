# Formato binario experimental

Máximo 1 MiB. Intervalos con final exclusivo.

| Bytes | Campo |
| --- | --- |
| 0–8 | ASCII EYRAX01 más byte cero |
| 8–24 | ID aleatorio de bóveda |
| 24–40 | Sal Argon2id |
| 40–64 | Nonce de clave envuelta |
| 64–112 | Clave cifrada con tag de 16 bytes |
| 112–136 | Nonce de carga |
| 136–fin | Carga cifrada con tag de 16 bytes |

Argon2id v1.3 genera 32 bytes a partir de los bytes exactos de la clave maestra (16–1024 bytes) y la sal. Parámetros m=65536 KiB, t=3, p=4. XChaCha20-Poly1305 autentica bytes 0–40 al envolver la clave de bóveda de 32 bytes. La carga usa esa clave y autentica bytes 0–112. JSON UTF-8 descifrado: `revision` (u64), `entry` con campos string `category`, `group`, `subgroup`, `title`, `username`, `url`, `password`. Se rechazan campos desconocidos.

API Rust: `Vault::demo`, `Vault::open`, `Vault::save_new`, `Vault::propose` y `Vault::confirm`. Cerrar libera la instancia. Confirmar modifica memoria y consume una propuesta de la sesión y revisión activas. Guardar exige una ruta nueva.

## Carga con varias entradas

Se conserva la cabecera binaria y el cifrado. Los guardados nuevos usan JSON con `revision` y `entries`, una lista de objetos con `id` (u64) y `entry` (campos anteriores). El lector acepta el formato de una sola entrada y le asigna ID 0 conservando la revisión. El ejecutable original solo lee la carga antigua.

Los IDs nuevos se asignan a partir de la revisión de creación, se guardan en orden creciente y no se reutilizan dentro de una secuencia de revisiones. Hasta 128 entradas. Cualquier cambio de la bóveda invalida las propuestas previas de la sesión. `propose_for` vincula la propuesta a un ID específico. Categoría, grupo y subgrupo siguen almacenados como texto en cada entrada.
