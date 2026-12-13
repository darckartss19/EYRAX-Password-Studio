# CL05: límite de solicitudes y base no disponible (T17)

Fecha: 2026-12-13. Autor: Claude. Datos ficticios, .NET 10.0.16, PostgreSQL 17.7 aislado en loopback.

## Defecto corregido

El servicio aplicaba un único límite de 120 solicitudes por minuto a todos los usuarios juntos. Un invitado autenticado podía agotarlo leyendo una copia y dejar al propietario con HTTP 429, sin poder sincronizar ni revocar ese mismo acceso.

`services/sync/api/Program.cs` aplica ahora el límite por separado a cada `sub`. La autorización se ejecuta antes, así que el `sub` ya está verificado. El valor de 120 y la respuesta 429 del contrato no cambian.

| Comprobación | Antes | Después, multiusuario | Después, privado |
|---|---|---|---|
| El invitado alcanza su propio 429 | Pasa | Pasa | Pasa |
| El propietario sincroniza y llega a la revocación con el invitado limitado | Falla: 429 | Pasa | Pasa |
| Base inaccesible: 500 sin servidor, usuario ni controlador en la respuesta | No ejecutada | Pasa | Pasa |
| Resto de la prueba de la API | Pasa | Pasa | Pasa |

La revocación se comprueba sobre una copia ya revocada: el servicio responde 404, no 429.

## CL07: conexión perdida a mitad de una escritura

La prueba retiene la fila de la bóveda, envía una operación y termina la conexión de la API mientras espera. Comprobado en los dos modos: la API responde 500, la revisión y el número de operaciones no cambian, el reintento idéntico se aplica (201) y un segundo reintento devuelve el mismo recibo (200). No hizo falta cambiar la API.

## Límites

- El límite está en la memoria de cada proceso: varias instancias lo multiplican y un reinicio lo borra.
- Los dispositivos de un mismo propietario comparten su límite.
- Las solicitudes con token ausente o inválido reciben 401 antes del límite y no se cuentan. La protección ante ese volumen corresponde al proxy de entrada, sin configurar.
- La base inaccesible se probó con un puerto cerrado. No se reinició PostgreSQL ni se cortó la red entre el cliente y la API.

## Repetición

Compilar y ejecutar como indica `services/sync/README.md`. Registros: `work/claude-cl05-red.log`, `claude-cl05-multi.log` y `claude-cl05-private.log`; para CL07, `claude-cl05-multi-cl07.log` y `claude-cl05-private-cl07.log`.
