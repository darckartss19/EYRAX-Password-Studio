# CL04: respaldo y restauración del servicio (T17)

Fecha: 2026-12-13. Autor: Claude. Datos ficticios, PostgreSQL 17.7 en Windows, dos instancias aisladas en loopback. No es un despliegue ni una prueba de producción.

## Qué se probó

`services/sync/backup.test.mjs` crea una instancia con las cinco migraciones, añade operaciones, dispositivos y copias compartidas, la respalda con `pg_dump`, sigue trabajando y restaura el respaldo en una segunda instancia.

| Comprobación | Resultado |
|---|---|
| Restaurar sin los roles falla y no deja un esquema a medias | Pasa |
| Filas de las cuatro tablas idénticas a las del momento del respaldo | Pasa |
| Propietarios, `SECURITY DEFINER`, `search_path`, permisos y restricciones idénticos | Pasa |
| Los tres roles de servicio siguen sin leer las tablas | Pasa |
| Un reintento devuelve su recibo original (`replayed:1`) | Pasa |
| Lo revocado antes del respaldo sigue revocado | Pasa |
| Tras el cierre previo a reabrir, los dispositivos y la copia comprobados quedan sin acceso y un alta nueva lee el historial | Pasa |

Los permisos se comparan con `acldefault` porque la restauración deja implícito el permiso del propietario que el origen guarda escrito; son equivalentes.

## Hallazgos al restaurar un respaldo antiguo

1. **Las revocaciones posteriores se deshacen.** Un dispositivo revocado después del respaldo volvió a escribir y una copia compartida revocada volvió a entregarse. El cierre descrito en `services/sync/README.md` lo corta antes de abrir la API.
2. **Puede haber divergencia oculta.** El dispositivo A había confirmado la revisión 3. Tras restaurar la revisión 2, otro dispositivo publicó una revisión 3 distinta. La consulta de A desde la revisión 3 respondió `empty`, es decir, «al día», con contenidos diferentes. Antes de ese momento el servicio sí responde `invalid`.

El segundo punto no tiene corrección aquí. El cliente Rust guarda el identificador de bóveda y el número de revisión remota, según la lectura de `crates/vault/src/sync_http.rs`; no guarda nada que distinga dos historiales con el mismo número. No se reprodujo con el cliente, solo en SQL.

**Solicitud a Codex (contrato y núcleo):** añadir al cursor y al punto remoto un identificador de historial que cambie en cada restauración, o el resumen de la última operación, para que el servidor rechace un punto de otro historial. La parte del servicio se puede hacer en T17 cuando el contrato esté fijado.

## Límites

- El ensayo llama a las funciones SQL con los roles de servicio; no pasa por HTTP ni por la API restaurada.
- Sin recuperación a un instante (WAL), respaldo programado, cifrado del archivo, volumen grande ni cambio de versión mayor de PostgreSQL.
- T17 sigue abierta: faltan límites y fallos de red, y migraciones sobre una base con datos.

## Repetición

Desde la carpeta de sesión: `node outputs/EYRAX/services/sync/backup.test.mjs work/postgresql/pgsql/bin work`. Registro: `work/claude-cl04-backup.log`. Las instancias se detienen al terminar; sus carpetas `work/pg-backup-*` se conservan y no deben publicarse.
