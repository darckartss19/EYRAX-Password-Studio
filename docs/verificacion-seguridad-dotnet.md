# Corrección de dependencia y runtime .NET — C04, 2026-12-11

## Hallazgo y alcance
El [aviso oficial GHSA-jhxf-6qff-p2jg / CVE-2026-128145](https://github.com/advisories/GHSA-jhxf-6qff-p2jg), publicado el 8 de diciembre y actualizado el 10, describe consumo excesivo de CPU al validar JSON/CBOR manipulado. Incluye Microsoft.Bcl.Cryptography y runtimes .NET 10.0.0–10.0.15; versión corregida 10.0.16. La cadena local era JwtBearer → IdentityModel → Microsoft.IdentityModel.Tokens 8.19.2 → Microsoft.Bcl.Cryptography 10.0.2. El host local tenía .NET y ASP.NET Core 10.0.15. Este hallazgo se confirmó desde manifiestos, lockfiles, salida del host y fuente oficial; no se ejecutó un ataque de agotamiento de CPU.

## Cambio aplicado
- Referencia directa a Microsoft.Bcl.Cryptography 10.0.16 en el proyecto API. NuGet regeneró los dos lockfiles; esa fue la única versión de paquete que cambió. No se editaron hashes de paquetes a mano ni se cambió el resto de dependencias.
- RuntimeFrameworkVersion=10.0.16 en API y ejecutable de pruebas. Los runtimeconfig generados exigen Microsoft.NETCore.App y Microsoft.AspNetCore.App 10.0.16. Esto evita que una máquina que solo tiene 10.0.15 arranque silenciosamente el candidato nuevo.
- Runtime aislado de pruebas en work/dotnet-10.0.16. Archivos ZIP oficiales de builds.dotnet.microsoft.com: runtime .NET y ASP.NET Core 10.0.16, verificados por SHA-512 contra los metadatos oficiales de la rama 10.0. La instalación anterior se conserva, sin cambios de configuración global ni servicios del sistema.
- Se integran las pruebas CL02 de Claude de lectura por elemento/destinatario y el arreglo de obtención de ExitCode del lanzador PostgreSQL. No cambia la lógica de autorización de API ni el SQL.

## Comprobación realizada por Codex

| Comprobación | Resultado |
|---|---|
| Restore con evaluación nueva y lockfiles regenerados | Correcto; Bcl.Cryptography 10.0.2 → 10.0.16 en ambos archivos, sin otra versión cambiada. |
| Build con RestoreLockedMode=true y NU1903 como error | 0 advertencias, 0 errores. SDK existente 10.0.404, salida en work/sync-security-build. |
| Host antiguo 10.0.15 intentando el ejecutable nuevo | Rechazado antes de ejecutar pruebas: requiere 10.0.16, salida -2147450730. |
| Host aislado y mínimo de ambos runtimeconfig | Microsoft.NETCore.App y Microsoft.AspNetCore.App 10.0.16. |
| API en modo multipropietario, runtime parcheado y PostgreSQL temporal | 4 bloques PASS; sin errores del controlador. |
| API en modo privado, runtime parcheado y PostgreSQL temporal | 4 bloques PASS; sin errores del controlador. |
| NuGet, --vulnerable --include-transitive, fuente nuget.org | Consulta correcta, no devolvió paquetes vulnerables en el árbol examinado. Es evidencia de ese catálogo/fecha, no una auditoría integral. |

Los cuatro bloques son administración/revocación de dispositivos; compartición con vencimiento/revocación; aislamiento por concesión/destinatario y rechazo de escritura; y API autenticada, roles PostgreSQL, reintentos, conflictos y paginación. Se ejecutaron los mismos cuatro en dos modos, no ocho casos funcionales distintos. Los JWT y certificados eran efímeros y los datos ficticios.

## Reproducción y evidencias
Desde la carpeta de sesión, utilizar work/dotnet/dotnet.exe para el SDK disponible y work/dotnet-10.0.16/dotnet.exe como host de ejecución verificado. Compilar api-tests/Eyrax.Sync.Tests.csproj con --artifacts-path work/sync-security-build y -p:RestoreLockedMode=true. El SDK anterior se usó solo como herramienta local de compilación; no se presenta como una instalación completa del SDK parcheado.

Ejecutar services/sync/test-api.ps1 con las rutas absolutas de PostgreSQL, host parcheado, ensamblado generado y work. Repetir con Sync__PrivateOwnerId=00000000-0000-4000-8000-000000000002 para modo privado. El script crea y detiene su PostgreSQL aislado en loopback. No se abre un servicio público.

Para consultar paquetes con salidas de compilación fuera del proyecto, usar UseArtifactsOutput=true y ArtifactsPath apuntando al mismo work/sync-security-build; después dotnet list ... package --vulnerable --include-transitive --format json --no-restore. El primer intento de consulta, sin esas propiedades, no encontró assets; se corrigió la ruta antes de obtener el resultado citado.

Evidencia local fuera del repositorio: work/dotnet-10.0.16-metadata.json, C04-before, C04-restore.log, C04-build.log, C04-old-runtime-refused.log, C04-audit.json, C04-api-multi.log, C04-api-private.log y C04-security-evidence.json. No publicar claves efímeras, archivos PostgreSQL ni bóvedas. El informe CL02 de Claude documenta el aviso antes de esta corrección; este informe actualiza su estado, sin borrar su evidencia histórica.

## Límites
Corrección aplicada y probada al candidato local del servicio. No hay servidor de producción actualizado, despliegue remoto, IdP real ni prueba entre dispositivos físicos. Se conserva el runtime anterior para otras herramientas: no se afirma que todo el PC esté parcheado. Distribuir el servicio exige un runtime compatible 10.0.16 o posterior corregido, no solo copiar el DLL. No se modificaron cuotas, suscripciones o APIs de inferencia.