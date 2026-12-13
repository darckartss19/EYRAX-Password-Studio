# C08: conciliación de fuente, paquetes y evidencia

Fecha: 2026-12-11. Codex. Esta actualización de T01 sustituye las conclusiones de actualidad del informe inicial del mismo día; conserva ese informe como historial. No es aceptación de beta ni repetición de todas las pruebas.

## Diferencias comprobadas

| Componente | Fuente o artefacto | Resultado y límite |
|---|---|---|
| Tauri | `apps/tauri/src-tauri/tauri.conf.json` | Versión 0.1.0, bundle desactivado; no acredita canal de actualizaciones de producción. |
| Android entregado | `outputs/EYRAX-Android-local-v0.1.12-debug.apk`, fuera del repositorio | 5.271.327 bytes; SHA-256 `190BB7A71E8F9F6284CF85DA991EC536EDEF483621A003E065E9430DC4976232`. Entrega CL01-b anterior a C06. |
| Android de ensayo CL03-b | `work/claude-cl03b-final/app-debug.apk` | 6.424.111 bytes; SHA-256 `3FF35F2E7C89D2A9A65708E93ADDF44222762400F7A80EEF4CFB6BA1785BF1E9`. Misma versión 13/0.1.12-local que el entregado, **contenido distinto**. No sustituir uno por otro por el nombre o versión. |
| Instrumentación CL03-b | `work/claude-cl03b-final/app-debug-androidTest.apk` | 1.110.473 bytes; SHA-256 `0A418AC4FC94A199A86BE29431F551A1779F775AC328DA03175F5C5FD3B33A49`. Suite separada: API 36 8/8; API 26 7/8, recreación falla. |
| Núcleo de producción | `crates/vault/src/lib.rs` | SHA-256 `C841C6C155ACA3EDEC5AC8192F9F5B1E15E31927A7518CAD8A42E36F61565240`, coincide con evidencia final C06. No hay nueva modificación del núcleo en C07/C08. |
| Pruebas de almacenamiento | `crates/vault/src/storage_tests.rs` | SHA-256 `ED2F829C340073C7A0458FCE2A82F2A212A975D2F61690087F92CB36EB7F5BEE`, coincide con C07. Siete pruebas pasaron; una fixture ignorada en enumeración se ejecutó en los dos procesos hijos controlados. |
| Instalador de ensayo | Recibo `work/lifecycle-final-evidence-2026-12-11.json` | A → B → desinstalación documentados: salidas 0, payload B comprobado y datos ficticios conservados/reabribles. Revisión del episodio inicial de accesos directos sigue pendiente; no generaliza a cualquier PC. |

Los prefijos `outputs/` y `work/` de esta tabla parten de la carpeta de sesión, padre del repositorio. Los hashes se recalcularon con `Get-FileHash -Algorithm SHA256`; el inventario local está en `work/C08-artifact-audit.json`.

`aapt2 dump badging` sobre el APK CL03-b confirma minSdk 26, targetSdk 36 y ABI arm64-v8a/x86_64. Declara solo el permiso interno DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION; no INTERNET. Esto comprueba manifiesto, no seguridad completa ni comportamiento en teléfono físico.

## Revisión de la entrega de Claude

Se cotejaron los resultados finales de instrumentación, sus fallos y los hashes archivados. La URI original y recreación/rotación/Home son pruebas independientes. La sonda genérica también falla en API 26 y sugiere una interacción del gestor de ventanas; no prueba que todos los relanzamientos ni todos los teléfonos Android 8 estén afectados, ni excluye todos los defectos de la app. No se acepta cerrar R1 ni T13 con 7/8. Claude abrió CL03-c para investigar una corrección y mantiene sus archivos bajo T13.lock.

Este cotejo de CL03-b es lectura de evidencia existente, **no una nueva ejecución de emuladores por Codex**. Las ejecuciones CL03-c deben verificarse por separado con la pareja final de APK, incluyendo identidad de los paquetes instalados y comprobación de las protecciones conservadas.

## Pendientes que permanecen

T01 sigue abierto: faltan la matriz completa de todos los paquetes y la trazabilidad reproducible de cada compilación. El mismo versionCode en dos APK distintos impide identificar la entrega solo por versión. Antes de distribuir un nuevo candidato se requiere versión inequívoca, hashes, ABI reconstruidas y matriz final aprobada.

La prueba de muerte real de proceso, teléfono físico, USB físico, identidad remota, passkeys y canal de producción conservan sus condiciones de aceptación. No se añadieron dependencias, servicios pagados, compilaciones simultáneas ni ampliaciones de cuota en C08.
