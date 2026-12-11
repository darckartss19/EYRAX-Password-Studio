# Cliente Tauri inicial: resultados observados

Entrega: `EYRAX-tauri-preview-gnu-windows-x64.zip`.
SHA-256: `076E612EC707611643D954CD28B93DBF84B30E3E4901868D090BD6A67198FE59`.

El ZIP contiene EYRAX-Tauri.exe, WebView2Loader.dll y README.md. Es una compilación de desarrollo GNU sin firma, no un instalador MSVC de producción. El equipo de ejecución necesita WebView2. No mover el ejecutable separado del DLL.

## Código implementado

- `crates/desktop-session`: sesión Rust con creación y apertura de archivos reales cifrados, resumen sin contraseña, alta, revelación explícita, propuestas, aprobación/descarte, guardado a ruta nueva y bloqueo.
- `apps/tauri/src-tauri`: aplicación Tauri 2.12.7, rfd 0.18.0, diálogo nativo de archivos, ejecución de operaciones en trabajador, control de cierre con cambios y comandos registrados con capacidades locales.
- `apps/tauri/ui`: interfaz HTML/CSS/JavaScript local sin framework, lista y detalle, búsqueda, controles ocultos de contraseña, confirmación de cambio externo y estado de guardado. CSP y capability solo main/local/allow-dispatch; sin plugin shell o filesystem genérico.

La primera porción funcional no incorpora las funciones más avanzadas del cliente WinForms. Ese cliente se conserva mientras se completa la migración. Se mantienen pendientes SQLite, Tauri nativo completo, Android, extensión, passkeys y demás requisitos de estado-beta.md.

## Comprobaciones ejecutadas

1. Antes de implementar, las pruebas del puente fallaron por ausencia de Session y SessionError.
2. Dos pruebas de `eyrax-desktop-session` pasaron: ciclo crear/añadir/guardar/bloquear/abrir, rechazo de clave incorrecta y sobrescritura, bloqueo con cambios, lista sin contraseña, descarte y aprobación de propuestas y eliminación de propuesta al bloquear. Usan el motor criptográfico real y archivos temporales con datos ficticios.
3. `cargo fmt --all -- --check`, formato del paquete Tauri, Clippy del workspace con todos los objetivos y funciones y advertencias como errores, y Clippy del paquete nativo Tauri con advertencias como errores: código 0. Sintaxis JavaScript y script de compilación PowerShell: válidas.
4. `cargo check --locked` Tauri GNU: código 0. Compilación GNU con recursos embebidos custom-protocol: código 0. El enlazador emitió `.rsrc merge failure: multiple non-default manifests`; queda pendiente verificar y distribuir mediante MSVC, que es la ruta oficial de Tauri en Windows.
5. Renderizado Edge/Playwright 1.65.2 con IPC simulado: prueba pasada. Cubre entrada con sintaxis HTML tratada como texto, selección, máscaras, limpieza de campos, propuesta cancelada y confirmada, bloqueo con cambios, guardado y ausencia de almacenamiento local del navegador. La captura `apps/tauri/design/renderer-edge.png` corresponde exclusivamente a esta prueba simulada.
6. Arranque normal del ejecutable compilado: proceso vivo tras tres segundos, ventana «EYRAX Password Studio · Pruebas», cierre solicitado. Mismo resultado con ejecutable y DLL extraídos del ZIP en una carpeta nueva. Esto demuestra arranque, no el recorrido de diálogos nativos ni el cifrado a través de IPC.
7. `test_native_startup.py` está preparado, pero su ejecución con depuración remota y terminación forzada fue rechazada por revisión automática con el único motivo «blocked by policy». No se ejecutó ese recorrido y no se afirma que el IPC nativo esté validado de extremo a extremo. Se realizó únicamente el arranque normal y cierre solicitado descritos arriba.

La captura del renderizador se inspeccionó visualmente. No se midió cobertura global, no se repitió la API/PostgreSQL y falta revisión de las nuevas dependencias gráficas. No se garantizan borrado de copias administradas de secretos en JavaScript/WebView ni bloqueo automático por inactividad en esta entrega. Utilizar datos ficticios.

Fuentes técnicas consultadas: [requisitos Windows](https://v2.tauri.app/start/prerequisites/), [capabilities](https://v2.tauri.app/security/capabilities/), [comandos Rust](https://v2.tauri.app/develop/calling-rust/).
