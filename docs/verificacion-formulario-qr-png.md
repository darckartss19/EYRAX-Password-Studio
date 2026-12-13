# Paquete de prueba QR TOTP · 6 de diciembre de 2026

El lector PNG está conectado al formulario TOTP de Tauri. Carga el URI en el campo oculto; no configura el autenticador ni cambia la revisión de la bóveda. Guardar exige revisar los metadatos y confirmar. Cancelar conserva el texto escrito pero invalida la aprobación; cerrar o editar descarta respuestas pendientes.

El contrato IPC acepta el ID de entrada, nunca una ruta enviada por la interfaz. La ruta procede del selector nativo y se comprueba la sesión/entrada antes de abrirlo. El lector conserva sus límites: PNG estático de hasta 2 MiB, 2048 píxeles por eje, un millón de píxeles y un único QR TOTP válido. No usa cámara ni abre URLs. El PNG original se conserva y contiene la semilla; las copias administradas de secretos en WebView no tienen borrado físico garantizado.

## Verificado

- 26 pruebas Tauri aprobadas, ninguna fallida, en 18,69 segundos. Incluyen lectura de un PNG sintético real mediante el helper nativo, ausencia de mutación al leer, confirmación obligatoria, sesión bloqueada, entrada ausente, rutas prohibidas y errores sin nombre de archivo.
- 6 pruebas Node VM de interacción aprobadas: aprobación, texto seguro, cancelación, carga oculta e invalidación de respuestas tardías. Son pruebas con DOM simulado.
- Clippy en todos los destinos Tauri, con avisos como errores: aprobado. Formato Rust y sintaxis JavaScript comprobados.
- Cargo Audit del lockfile Tauri con QR habilitado: cero vulnerabilidades conocidas y sin errores de índice; persisten tres avisos informativos anteriores. Base RustSec `7720381ba9643c278c87f0a39c94c5e129d1522d`.
- Empaquetador GNU terminado durante la pausa: compilación en 1 min 15 s; manifiesto único y contexto de activación Windows válido. Se volvió a verificar el ejecutable extraído del ZIP al reanudar.
- Ejecutable SHA-256: `731B974ABB415A40EEDBC92244DA06DB3E5156976A56B6C9A1138A4B4B5FEBD5`.
- Graphify actualizado: 2457 nodos, 5328 relaciones y 152 comunidades, modo solo código y sin backend IA.

Registros locales en `work`: `qr-form-tauri-tests.log`, `qr-form-renderer-green.log`, `qr-form-tauri-clippy.log`, `qr-form-audit-tauri.json`, `qr-form-build.log`, `qr-delivery-manifest.log` y `qr-form-graphify.log`. Fixture público: `apps/tauri/tests/fixtures/totp-public.png`, documentado junto al archivo; no contiene datos de cuentas reales.

## Alcance pendiente

No se probó el selector o el recorrido completo en una ventana real de esta compilación: el control de ventanas no está disponible actualmente. MockRuntime comprueba el contrato IPC, el DOM simulado comprueba interacción y el helper sí lee un archivo real. No se transfieren a este binario los recorridos gráficos de versiones anteriores.

La elección del modo de la nueva guía visual sigue pendiente; no se ha realizado esa revisión. Es un paquete experimental de prueba, no una certificación de la beta completa. Android conserva su APK 0.1.11. Cámara, JPEG, QR Android, dispositivos/proveedores reales y auditoría independiente siguen pendientes.
