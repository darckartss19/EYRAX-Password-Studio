# ASP.NET Core y PostgreSQL

La migración `005_shares.sql` habilita la entrega administrada de copias cifradas. Configura `ConnectionStrings__Shares` con un usuario miembro de `eyrax_sync_shares`. El propietario publica el archivo cifrado con `PUT /v1/shares/{id}` y los campos `vaultId`, `recipient`, `envelope` (Base64) y `expiresAt` (UTC, hasta siete días). El invitado autenticado con ese `sub` descarga el archivo con `GET /v1/shares/{id}`. El propietario revoca la entrega con `DELETE /v1/shares/{id}`. La excepción al modo privado se limita a la descarga de una copia concedida. El código de descifrado viaja aparte y la revocación corta futuras descargas.

Para un despliegue privado, configura `Sync__PrivateOwnerId` con el UUID del propietario que emite el proveedor de identidad como `sub`. La API rechaza tokens de otros propietarios, incluidos los que tienen permiso de administración. Si omites la variable, se aplica el aislamiento de propietarios de cada bóveda y dispositivo. La opción limita el acceso a la API. La emisión de permisos sigue a cargo del proveedor de identidad.

Con `ConnectionStrings__DeviceAdmin` configurada, la API expone `POST /v1/devices/{deviceId}` y `DELETE /v1/devices/{deviceId}`. Esta conexión debe usar un usuario miembro únicamente de `eyrax_sync_device_admin`. El emisor debe reservar la declaración `eyrax_permission=manage_devices` a sesiones autorizadas para administrar los dispositivos del propietario. La API toma el propietario de `sub`. En PostgreSQL 17.7 se verificaron el rechazo de un token de sincronización ordinario, el alta, la separación entre propietarios, el acceso del dispositivo nuevo y la pérdida de acceso tras revocar. El emisor de producción y la distribución de claves quedan por integrar.

El auxiliar de escritorio admite `eyrax-sync autorizar <origen-https> <id-dispositivo>` y `eyrax-sync revocar <origen-https> <id-dispositivo>`. Ambos leen el token administrativo de la entrada estándar. La prueba `desktop-test.ps1` comprueba el rechazo del token ordinario, el alta y la revocación por HTTPS y el rechazo al reutilizar un identificador revocado.

Para transferir la clave en la demo, ejecuta `eyrax-sync exportar-clave ARCHIVO UUID_BÓVEDA UUID_DISPOSITIVO` y envía la clave de sincronización hexadecimal por la entrada estándar. El auxiliar crea el archivo cifrado sin sobrescribir y devuelve un código aleatorio de 64 caracteres hexadecimales. Entrega el archivo y el código por canales separados.

En el destino, `eyrax-sync descargar-transferencia ORIGEN BÓVEDA DESTINO UUID_BÓVEDA UUID_DISPOSITIVO ARCHIVO` lee la contraseña de la bóveda local, el token de sincronización y el código de transferencia en tres líneas por la entrada estándar. Verifica la bóveda y el dispositivo indicados antes de solicitar la descarga. El código permite abrir el archivo a quien disponga de ambos y conozca los identificadores. La autorización del servidor se verifica aparte con el token.

La migración [004_devices.sql](004_devices.sql) añade el alta y la revocación de dispositivos mediante un rol administrativo independiente. El servicio de sincronización carece de esos permisos. El proceso que aprovisione dispositivos debe verificar la identidad y el consentimiento del propietario antes de llamar a las funciones. Un ID revocado no se puede reutilizar. Pasaron 39 comprobaciones en PostgreSQL embebido. La entrega de claves y el flujo de emparejamiento quedan pendientes.

La prueba automatizada de escritorio también verificó el conflicto HTTP 409 y la descarga de la copia remota. El archivo local conservó exactamente sus bytes y la edición «Cambio B». La copia cifrada se abrió por separado y mostró «Cambio A», publicado por el otro dispositivo ficticio.

La prueba de escritorio también provocó un fallo de guardado con un destino existente. El primer POST devolvió 201. El destino y la sesión abierta se conservaron. Al reabrir la bóveda original, el reintento devolvió 200 y confirmó la misma revisión 1. La sesión receptora mostró las dos entradas ficticias.

La prueba [desktop-test.ps1](desktop-test.ps1) verificó el ejecutable WinForms, el auxiliar Rust, Kestrel por HTTPS y PostgreSQL. La sesión emisora obtuvo HTTP 201 y la receptora obtuvo HTTP 200 y mostró dos entradas. Se invocó el flujo de la ventana de forma automatizada. Para repetirlo, extrae una copia del paquete en una carpeta de trabajo, reemplaza solo allí el auxiliar por uno compilado con `--features sync-local-test`, indica esa carpeta en `EYRAX_DESKTOP_TEST_DIR` y usa la ruta absoluta del script en `EYRAX_RUST_TLS_TEST` antes de ejecutar `test-api.ps1`. El auxiliar del paquete distribuido se compila sin esa opción.

La ventana distingue conflicto, acceso rechazado, fallo de conexión y cambios locales pendientes mediante códigos de salida del proceso auxiliar. Se verificaron los cinco mensajes y se ejecutó el auxiliar contra un puerto local sin servicio para confirmar el código de conexión y la ausencia de un archivo de destino. Queda pendiente la prueba del recorrido autenticado desde la ventana.

La migración [001_replica.sql](001_replica.sql) define el registro de operaciones y la transacción de escritura. El servicio debe pasar el propietario y dispositivo desde la identidad autenticada. La función bloquea la fila del dispositivo y de la bóveda, valida pertenencia y revocación, resuelve reintentos por ID y después compara la revisión base.

La migración [002_pull.sql](002_pull.sql) lee hasta 100 operaciones en orden de revisión. Devuelve la revisión para la siguiente página si quedan operaciones. La API deberá emitir y verificar el cursor ligado a la bóveda antes de pasar esa revisión a SQL.

La migración [003_roles.sql](003_roles.sql) requiere un administrador de la base de datos. Separa el rol propietario sin inicio de sesión del rol de ejecución de la API. El rol de ejecución recibe acceso al esquema y permiso para invocar `push` y `pull`. Las funciones usan un `search_path` fijo y referencias calificadas. Aprovisionar por separado el usuario de conexión del servicio con membresía únicamente en `eyrax_sync_api`. El servicio sigue siendo la frontera de autenticación y debe obtener propietario y dispositivo de la identidad verificada.

La prueba [replica.test.mjs](replica.test.mjs) pasó 29 comprobaciones secuenciales contra PostgreSQL embebido con PGlite 0.5.16. Cubre paginación, aislamiento, revocación, reintentos, conflictos, límites y permisos de los roles.

La prueba [concurrency.test.mjs](concurrency.test.mjs) pasó contra PostgreSQL 17.7 en Windows. Dos conexiones del rol de la API enviaron operaciones sobre la revisión 0. Una tercera conexión observó el bloqueo mediante `pg_blocking_pids`. Solo se guardó una operación. La segunda recibió un conflicto y el reintento idéntico de la primera recuperó su recibo original. Para repetir, configura las variables estándar `PG*` para una instancia de pruebas vacía, con un administrador de migraciones, y ejecuta `node concurrency.test.mjs` con `psql` disponible. La prueba crea el esquema y los roles.

La [API ASP.NET Core 10](api/Program.cs) expone GET y POST del contrato. Usa JWT Bearer con autoridad HTTPS y audiencia configuradas. Los UUID de propietario y dispositivo vienen de las declaraciones verificadas `sub` y `device_id`. El cursor contiene el UUID de la bóveda y la revisión. SQL verifica el acceso y el rango en cada consulta. La capa SQL trata los sobres como bytes opacos.

Configurar `Sync__Authority`, `Sync__Audience` y `ConnectionStrings__Sync` con una cuenta miembro de `eyrax_sync_api`. Usar HTTPS en el despliegue.

La [prueba autenticada](api-tests/Program.cs) pasó en .NET 10.0.404 con PostgreSQL 17.7 y un usuario limitado. Verificó JWT firmado, audiencia incorrecta, dispositivo revocado, aislamiento por propietario, idempotencia, conflicto y paginación. El host de prueba inyecta metadatos OIDC estáticos con una clave efímera. Quedan pendientes el descubrimiento OIDC de un emisor externo y la sincronización desde clientes.

Para repetir, compila `api-tests/Eyrax.Sync.Tests.csproj` y ejecuta `test-api.ps1` indicando las rutas de PostgreSQL, dotnet, el ensamblado de pruebas y una carpeta de trabajo existente. El script crea y detiene una instancia local aislada. La distribución PostgreSQL debe incluir `initdb.exe`, `pg_ctl.exe` y `psql.exe`; el arranque usa salida separada para no retener la tubería de PowerShell con el servidor en ejecución.

La integración de invitaciones del puente de Tauri está en `crates/desktop-session/src/sync.rs`, prueba ignorada `sync::tests::shares_against_api`. Compila el ejecutable de pruebas de ese crate con `cargo test --locked -p eyrax-desktop-session --lib --no-run`, indica su ruta absoluta en `EYRAX_RUST_TLS_TEST` y selecciona `EYRAX_RUST_TLS_FILTER=sync::tests::shares_against_api` antes de ejecutar `test-api.ps1`. La ejecución comprueba publicación, destinatario, duplicados, revocación, vencimiento y conservación local. Puede repetirse con `Sync__PrivateOwnerId=00000000-0000-4000-8000-000000000002` para el piloto privado. El lanzador exige exactamente una prueba aprobada; cero pruebas no cuentan como éxito. Ver `docs/verificacion-invitaciones-api-real.md` desde la raíz del repositorio.

Para el recorrido Rust por HTTPS, compila las pruebas del núcleo con `cargo test --locked --lib --no-run` y establece `EYRAX_RUST_TLS_TEST` con la ruta absoluta del ejecutable de pruebas antes de llamar a `test-api.ps1`. En Windows con PostgreSQL 17.7, un dispositivo envió y reintentó la revisión 1. El segundo descargó y reabrió la bóveda con dos entradas. Su siguiente consulta quedó vacía. Luego añadió una entrada y publicó la revisión 2. El primero descargó el cambio y reabrió la bóveda con tres entradas y el punto de sincronización en revisión 2. Se usaron certificado efímero, clave de sincronización en memoria y metadatos OIDC estáticos.

La misma prueba hace que ambos clientes muevan la misma entrada desde la revisión 2. El primero publica la revisión 3 y el segundo recibe HTTP 409. El segundo conserva su edición y su punto remoto en revisión 2. Una descarga posterior se bloquea mientras esa edición local está pendiente y no crea una instantánea de destino.

El segundo cliente descarga la revisión 3 en una copia cifrada separada, reaplica manualmente su movimiento y publica la revisión 4. El primero descarga y vuelve a abrir la revisión 4 con las tres entradas. La copia de la revisión 3 conserva el movimiento original. Este recorrido pasó por HTTPS con ASP.NET Core y PostgreSQL 17.7. Falta exponer la resolución en la ventana.

Para repetir con Node y `@electric-sql/pglite` instalado, ejecuta `node replica.test.mjs` desde esta carpeta.

La prueba Rust `https_retry_and_redirect` usa un servidor TLS local con un certificado efímero confiado solo en la prueba. Verifica POST con token ficticio, bytes idénticos en los recibos 201 y 200, y rechazo de HTTP 307. El cliente Rust usa conexión directa y no toma un proxy de las variables de entorno. La integración de este transporte con ASP.NET Core y PostgreSQL sigue pendiente.

La prueba Rust de recuperación de envío simula un recibo válido, provoca un fallo de guardado en un destino existente y reabre la bóveda y la operación pendiente. Comprueba que se reenvían los mismos bytes y que el punto confirmado se recupera al reabrir la nueva instantánea. El escenario usa un servidor simulado. La idempotencia de la API se verifica por separado con PostgreSQL.

El cliente Rust tiene transporte HTTPS de lectura y escritura. `PreparedPush` permite guardar el cuerpo cifrado en un archivo nuevo y volver a abrirlo para repetir la misma solicitud. La reapertura exige la clave y el contexto de operación originales y valida que el recibo corresponda al ID y revisión esperados. Falta integrar el archivo pendiente en el flujo de la aplicación, y probar el transporte Rust contra la API real. El método push_and_save comprueba que la instantánea enviada coincide con la abierta, valida el recibo y guarda el nuevo punto en una instantánea cifrada. Dos pruebas del módulo y Clippy pasaron. Si falla el guardado, el punto anterior permanece y se conserva la operación para reintentar.

El núcleo Rust implementa el [sobre cifrado v1](../../contracts/sync-envelope-v1.md), la validación de páginas JSON y la aplicación de instantáneas verificadas a un archivo nuevo. El receptor guarda la revisión local, la revisión remota y el identificador de la bóveda dentro de la misma carga cifrada. Al reabrir, rechaza un punto anterior o distinto y conserva los cambios locales sin sincronizar. Este punto es local a cada réplica y se omite en sobres de sincronización. Cinco pruebas de sincronización Rust y Clippy pasaron. La prueba de reanudación aplica dos respuestas JSON consecutivas y vuelve a abrir la instantánea cifrada entre ellas. Quedan pendientes el transporte, la provisión de claves y la recuperación frente al reemplazo del archivo completo por una versión anterior.

Contrato independiente de invitaciones: [OpenAPI](../../contracts/shares-v1.openapi.json).

La API admite 120 solicitudes por minuto para cada `sub` verificado, contadas en la memoria de cada proceso. Ver `docs/verificacion-servicio-limites.md` desde la raíz.

## Respaldo y restauración

1. Respaldar con un administrador: `pg_dump -Fc -n eyrax_sync -f ARCHIVO`. El archivo contiene sobres cifrados y también identificadores de propietarios, dispositivos y destinatarios: guardarlo con acceso restringido. No incluye roles ni contraseñas.
2. En una instancia nueva, crear `eyrax_sync_owner`, `eyrax_sync_api`, `eyrax_sync_device_admin` y `eyrax_sync_shares` como `NOLOGIN`, sin aplicar las migraciones.
3. Restaurar con `pg_restore --exit-on-error --single-transaction -d BASE ARCHIVO`.
4. Con la API todavía detenida, cerrar lo que el respaldo pueda haber revivido:

```sql
UPDATE eyrax_sync.devices SET revoked_at = now() WHERE revoked_at IS NULL;
UPDATE eyrax_sync.shares SET revoked_at = now() WHERE revoked_at IS NULL;
```

5. Crear los usuarios de conexión con sus membresías, iniciar la API y dar de alta los dispositivos con identificadores nuevos. Las copias compartidas se publican otra vez.

Restaurar un respaldo antiguo pierde las operaciones posteriores. Un cliente que ya las había recibido puede quedar divergente sin aviso cuando el servidor alcance otra vez su número de revisión; el cierre anterior no lo corrige. Conservar las bóvedas locales y compararlas antes de seguir. Ensayo: `node backup.test.mjs BIN_POSTGRESQL CARPETA_TRABAJO`. Detalle en `docs/verificacion-servicio-respaldo-restauracion.md` desde la raíz.
