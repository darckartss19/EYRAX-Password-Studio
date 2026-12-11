# Invitaciones remotas: lectura y revocación — 21 de noviembre de 2026

Se incorporó `ShareAccess` al puente Rust y dos acciones estrictas de Tauri: `read_remote_share` y `revoke_remote_share`. La lectura autentica y descifra una sola entrada; no abre ni adopta una bóveda. La revocación exige confirmación explícita además de la autorización del servidor. El token y la clave decodificada usan memoria Zeroizing en Rust. No se alteró el formato criptográfico.

La interfaz ofrece Abrir copia compartida → Usar invitación remota. Pide servidor HTTPS, token, UUID y código independiente para leer. El propietario puede revocar sin el código. Limpia token/código al enviar o cerrar, presenta la contraseña oculta y descarta respuestas tardías si se cerró la ventana. No hay almacenamiento del navegador ni garantía de borrado físico de memoria JavaScript.

## Evidencia actual

- Prueba inicial fallida por API ausente: `work/share-access-red.log`.
- Puente Rust: **15 pruebas pasadas**, `work/share-access-all.log`. Dos nuevas cubren validaciones antes de red y lectura de sobre cifrado por TLS real, código incorrecto, confirmación de revocación, estados 403/404 y conservación de la bóveda local. El servidor de esta prueba es una fixture local, no ASP.NET/PostgreSQL.
- Tauri: **19 pruebas pasadas**, `work/tauri-remote-share-tests.log`. La nueva prueba usa MockRuntime y comprueba origen remoto rechazado, código inválido, revocación sin confirmar, campos adicionales rechazados y ausencia de adopción de bóveda.
- Interfaz de invitación en Edge con IPC simulado: PASS, `work/remote-share-renderer.log`. Incluye metadatos tratados como texto, máscara, limpieza, error, confirmación y respuesta tardía tras Escape. Imágenes: `work/remote-share-renderer-form.png` y `work/remote-share-renderer.png`.
- Suite gráfica previa completa: PASS, `work/tauri-renderer-after-remote-share.log`.
- Clippy del workspace con todos los targets/features y `-D warnings`: PASS, `work/share-access-clippy.log`.
- Compilación del escritorio: PASS, `work/tauri-remote-share-build.log`. Persiste la advertencia GNU de combinación de manifiestos `.rsrc`.
- Graphify local: 1558 nodos, 3129 relaciones, 85 comunidades.

Las rutas `work/` son relativas a la carpeta principal de trabajo.

## Paquete y límites

Nuevo ZIP: `outputs/EYRAX-tauri-invitaciones-gnu-windows-x64.zip`, relativo a la carpeta principal. Contiene EXE, WebView2Loader.dll y dos documentos; cada entrada se verificó contra su fuente. SHA256: `35B9FC9C1AA14ED078DF16AFC9C99AC5B622A3CEFDC6F518F9A4606CB2B2556B`.

Requiere Windows x64 y WebView2 Runtime. No es un instalador firmado. No incluye registro de host del navegador. En esta entrega no se ejecutó el recorrido de invitación en WebView2 nativo ni contra la API ASP.NET/PostgreSQL. La publicación de invitaciones desde Tauri y la prueba de vencimiento/revocación con el servidor real siguen pendientes. El lector no puede retirar una copia que ya recibió otra persona.

La beta completa conserva pendientes Android, passkeys, identidad/despliegue de producción y las verificaciones físicas y nativas indicadas en el estado general. Solo se usaron datos ficticios.
