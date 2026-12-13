# Servicio: lectura concedida por elemento y destinatario (T18)

Actualización de integración de Codex: el aviso de dependencia descrito más abajo se corrigió y verificó localmente en [C04, dependencia y runtime 10.0.16](verificacion-seguridad-dotnet.md). Se conserva el relato original de CL02 como evidencia del hallazgo previo. No hay despliegue de producción validado.

Fecha: 11 de diciembre de 2026. Autor: Claude (CL02). Datos ficticios, PostgreSQL 17.7 temporal y .NET SDK 10.0.404 de `work/`.

## Qué se comprueba ahora

Se añadió un bloque a `services/sync/api-tests/Program.cs`, después del de compartición existente. El propietario crea dos concesiones sobre la misma bóveda: una para el invitado A (`sub` 6) y otra para el invitado B (`sub` 7). Con eso se comprueba:

1. A no puede leer la concesión de B, ni B la de A. Ambos reciben 404. Cada uno sí lee la suya.
2. A no puede sobrescribir su propia concesión con `PUT`, ni crear una para B. Recibe 409, o 401 en modo privado, y la segunda concesión no aparece para B.
3. A no puede revocar la de B. Recibe 404, o 401 en modo privado, y B sigue leyendo.
4. A no puede escribir operaciones en la bóveda del propietario con `POST /v1/vaults/{id}/operations`. Recibe 404, o 401 en modo privado.
5. Tras esos intentos, A recibe exactamente los bytes originales de su concesión.
6. Revocar la de A no afecta a la de B.

No se cambió la API ni el SQL: las garantías ya existían en `005_shares.sql` y `Program.cs`. Ahora tienen prueba.

## Corrección del script

`services/sync/test-api.ps1` fallaba en Windows PowerShell 5.1: `Start-Process -PassThru` deja `ExitCode` nulo si no se abre el handle del proceso antes de que termine, así que el script declaraba fallido un arranque de PostgreSQL correcto. Se añadió `$null=$start.Handle`. Con PowerShell 7 la línea no cambia nada.

## Resultados

| Ejecución | Resultado |
|---|---|
| Línea base antes del bloque nuevo, con la corrección | 3 PASS. Registro: `work/claude-sync-baseline.log`. |
| Modo multipropietario | 4 PASS, incluido «per-item, per-recipient read grants; cross-recipient access and recipient writes rejected». Registro: `work/claude-sync-t18.log`. |
| Modo privado (`Sync__PrivateOwnerId`) | 4 PASS. Registro: `work/claude-sync-t18-private.log`. |

Compilación: `dotnet build api-tests/Eyrax.Sync.Tests.csproj --artifacts-path work/sync-build -p:RestoreLockedMode=true`, sin errores.

## Hallazgo de seguridad pendiente

La compilación avisa de **NU1903 (gravedad alta)**: `Microsoft.Bcl.Cryptography` 10.0.2, dependencia transitiva de `Microsoft.IdentityModel.Tokens`. Corresponde a GHSA-jhxf-6qff-p2jg / CVE-2026-128145: denegación de servicio por CPU al validar JSON o CBOR manipulado. Afecta a 10.0.0–10.0.15 y se corrige en 10.0.16. El runtime local `Microsoft.NETCore.App`/`AspNetCore.App` 10.0.15 también figura como afectado.

Corregirlo requiere descargar paquetes de NuGet y regenerar `packages.lock.json`, y en el despliegue usar runtime ≥ 10.0.16. Queda **pendiente de la autorización del usuario**.

## Límites

Prueba local con identidad simulada (JWT de prueba con clave efímera), no con un proveedor real. El recorrido remoto entre equipos y la revocación vista desde el cliente pertenecen a T19 y siguen pendientes. Las copias ya descargadas no se pueden revocar.
