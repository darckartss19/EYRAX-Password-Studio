# Revisión de dependencias del 22 de noviembre de 2026

Se detectó y corrigió en el bloqueo de Tauri el aviso **RUSTSEC-2026-0592**: `url` 2.5.8 podía agotar la pila al calcular el origen de URLs `blob:` anidadas. Se fijó `url` 2.5.9 mediante Cargo. El segundo escaneo ya no detecta esa vulnerabilidad. No se ha demostrado una explotación a través de la interfaz de EYRAX; se elimina una dependencia afectada sin esperar a demostrarla.

Fuente: [aviso RustSec fijado al commit analizado](https://github.com/RustSec/advisory-db/blob/d1fe6ac3eba823a3515e849045f36dc34543885d/crates/url/RUSTSEC-2026-0592.md). El aviso es del 20 de noviembre de 2026. No constituye una auditoría criptográfica de la bóveda.

## Herramientas e insumos

- Cargo Audit portátil 0.23.0, procedente de la [publicación oficial](https://github.com/rustsec/rustsec/releases/tag/cargo-audit/v0.23.0). Se contrastó el ZIP con el SHA-256 publicado por GitHub: `aafeb61206730029601a72e669a12231f8674427e6248d02f6cb382cb36d56b4`. No se ejecutó un instalador ni se instaló globalmente. La procedencia y las entradas del ZIP están en `work/dependency-audit/cargo-audit-tool-provenance.json` y `cargo-audit-archive-entries.json`.
- Base oficial RustSec: commit `d1fe6ac3eba823a3515e849045f36dc34543885d`, 1560 avisos. Se reutilizó la misma base en los escaneos anterior/posterior mediante `--no-fetch`, sin permitir una base obsoleta.
- SDK .NET local 10.0.404 y consulta nativa a NuGet con `--vulnerable --include-transitive --format json`. [Referencia del comando](https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-package-list).
- Para NuGet se copiaron únicamente los dos proyectos y sus archivos de bloqueo a `work/dependency-audit/nuget`, conservando sus referencias relativas. La restauración usó `--locked-mode`, `NuGetAudit=true` y `NuGetAuditMode=all`. Se comprobó igualdad SHA-256 con los originales; las cachés y resultados quedaron dentro de `work`.

## Resultados del escáner

| Insumo | Resultado | Evidencia bajo `work/dependency-audit` |
| --- | --- | --- |
| Workspace Rust: 164 paquetes del bloqueo | 0 vulnerabilidades detectadas; 1 aviso de mantenimiento | `rust-workspace.json`, `rust-audit-exits.json` |
| Tauri: 503 paquetes, antes | 1 vulnerabilidad en `url`; 3 avisos informativos | `rust-tauri.json` |
| Tauri: mismo bloqueo actualizado | 0 vulnerabilidades detectadas; permanecen los 3 avisos | `rust-tauri-patched.json`, `rust-tauri-patched-exit.json` |
| Servicio .NET: 10 paquetes directos/transitivos inventariados | Sin avisos conocidos devueltos por NuGet | `nuget-api.json`, `nuget-api-inventory.json` |
| Pruebas del servicio: 41 paquetes inventariados | Sin avisos conocidos devueltos por NuGet | `nuget-api-tests.json`, `nuget-api-tests-inventory.json` |

Los conteos de NuGet se solapan entre proyectos; no se suman como paquetes únicos. Un resultado sin avisos conocidos no demuestra ausencia de vulnerabilidades desconocidas ni revisión del código fuente de cada dependencia.

## Cambio verificado

Cargo actualizó `url` 2.5.8 → 2.5.9 y `form_urlencoded` 1.2.2 → 1.2.3. También resolvió la arista de `cssparser-macros` 0.7.1 desde `syn` 3.0.10 a 2.0.119, ambos dentro de su requisito declarado `>=2,<4`, sin cambiar la versión ni checksum del macro. El resto de registros del bloqueo permanece idéntico. El bloqueo del workspace, los proyectos .NET y sus bloqueos no cambiaron. La comprobación exhaustiva y los hashes están en `verify-inputs.py` e `input-verification.json`.

Se añadió `nested_blob_origins_are_opaque_without_recursive_stack_growth` a las pruebas existentes de Tauri. Conserva el origen esperado para HTTPS y un `blob:https:`, exige origen opaco para dos prefijos y prueba 10 000 prefijos sin recursión de pila. La aserción corta aparece primero para que una dependencia antigua falle sin llegar al caso profundo. El escáner positivo anterior proporciona la evidencia del problema; no se provocó un desbordamiento real contra el ejecutable anterior.

Pasaron las **20 pruebas de Tauri** con el bloqueo corregido (`tauri-tests-patched.log`, 18,68 segundos de ejecución después de compilar). Incluyen autorización IPC, origen/ventana, recuperación, historial, TOTP y la nueva regresión. No son recorridos del renderizador WebView2 real.

Después del ajuste del manifiesto Windows volvieron a pasar las **20 pruebas**, en 33,67 segundos (`tauri-tests-final.log`). Clippy con `--all-targets -- -D warnings` pasó (`tauri-clippy-final.log`, 44,91 s). No se suman ambas ejecuciones como 40 casos distintos.

La primera compilación normal GNU terminó con un aviso de dos manifiestos con ID 1. Se inspeccionaron los recursos: el manifiesto de controles comunes y el de MinGW colisionaban. Se añadió un manifiesto explícito con identidad EYRAX, Common Controls v6, rutas largas y `asInvoker`/`uiAccess=false`. Para GNU se conserva la regla `endfile` del GCC instalado, quitando solo su objeto `default-manifest.o`; no se modificó GCC ni se omitieron los demás objetos de inicio/finalización. [Referencia de specs de GCC](https://gcc.gnu.org/onlinedocs/gccint/Spec-Files.html).

El script de empaquetado incorpora esa corrección y llama a `verify-windows-manifest.ps1` antes de crear el ZIP. El verificador mapea únicamente recursos, exige un manifiesto ID 1 y comprueba los campos anteriores. También pide a Windows crear y liberar su contexto de activación, sin ejecutar la aplicación durante esa comprobación. [Referencia de lectura de recursos](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw).

El verificador rechazó el ejecutable extraído del ZIP anterior de autorrelleno por manifiestos duplicados (`previous-manifest-rejected.json`) y aceptó el nuevo (`tauri-manifest-final.json`). Una primera versión del XML con declaración inicial resultó inválida al incrustarse por el compilador de recursos; se eliminó esa declaración y se repitió la compilación y verificación, en vez de omitir el error. La compilación final sin avisos consta en `tauri-build-verified-manifest.log`.

La primera entrega compiló el binario final con `cargo rustc --locked --bin eyrax-studio-tauri -- -C link-arg=-specs=<archivo generado>`, utilizando el host GNU verificado y la caché local de `work/target-tauri`. Después se [ejecutó y verificó el empaquetador completo](verificacion-empaquetador-tauri.md) en la caché separada `target-tauri-package`: compilación, manifiesto, ZIP y contraste de sus tres archivos. El ZIP de seguridad original se conserva sin cambios y no se afirma igualdad binaria entre ambas compilaciones.

La prueba básica de arranque inició ese ejecutable con un perfil WebView2 nuevo dentro de `work`, esperó la cola de entrada y observó dos procesos WebView2 del perfil aislado. Cerró la aplicación y esos procesos; no abrió ninguna bóveda ni escribió credenciales (`desktop-smoke.json`). Esto no repite los recorridos de formularios/recuperación en el renderizador real ni certifica la interfaz completa.

Ejecutable final: SHA-256 `F3577ED45A1659533F1FF2E5AECD41CB6BDF135C944D38892DDFD2ADE20EE721`. Loader: `86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5`. ZIP: `outputs/EYRAX-tauri-seguridad-2026-11-22-gnu-windows-x64.zip`, experimental, debug y sin firma. La comprobación lee cada entrada del ZIP y compara su hash con el archivo preparado; los resultados están en `tauri-package-final.json`. El SHA-256 del ZIP se entrega además en un archivo de texto junto al paquete.

## Avisos que siguen pendientes

| Aviso | Situación comprobada y pendiente |
| --- | --- |
| `basic-toml` / RUSTSEC-2026-0374 | Sin mantenimiento. Aparece al habilitar `eyrax-mobile/bindgen`: UniFFI → Askama → macro de compilación. No aparece en el árbol normal sin esa función. Conservar el aviso y revisar una actualización compatible del generador; no se cambió UniFFI ni el código Kotlin generado. |
| `chrono` / RUSTSEC-2026-0543 | Sin mantenimiento. Figura en el bloqueo Tauri a través de `serde_with`; el árbol Windows actual no imprime una dependencia activa. Revisar las funciones/plataformas que lo activan antes de ampliar distribución. |
| `proc-macro-error` / RUSTSEC-2024-0370 | Sin mantenimiento. No aparece en el árbol activo `x86_64-pc-windows-gnu`. Falta resolverlo para los árboles que lo usan. |
| `glib` 0.18.5 / RUSTSEC-2024-0429 | Aviso de código no sólido en iteradores de variantes; corregido desde 0.20. No aparece en el árbol Windows activo. Sigue pendiente en el bloqueo multiplataforma; no se certifica un cliente Linux ni se fuerza una versión incompatible con GTK/Tauri. |

Los registros `tree-*.log` conservan las consultas. La primera consulta offline a todos los destinos no pudo descargar una dependencia de otro sistema; no se usa ese fallo como prueba de inocuidad. No se añadieron excepciones ni se ocultaron avisos. Cargo Audit puede salir con código 0 aun conservando estos avisos informativos; por eso se enumeran expresamente.

El APK Android 0.1.10 no cambia en este hito. No se repiten sus pruebas ni se revisan aquí vulnerabilidades de dependencias Maven/Gradle, extensión o JavaScript. Siguen pendientes revisión criptográfica externa, equipos físicos, identidad/operación de producción y funciones de la beta. Los ZIP anteriores de Tauri no reciben esta corrección automáticamente.
