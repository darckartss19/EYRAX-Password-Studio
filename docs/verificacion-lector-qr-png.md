# Lector local de QR TOTP: motor PNG · 6 de diciembre de 2026

## Implementación

Se añadió `crates/desktop-session/src/qr.rs`, bajo la función opcional Cargo `qr`. Lee un archivo PNG local y devuelve un URI TOTP en un contenedor que borra su texto al liberarse. No abre URLs, consulta servidores, usa cámara ni modifica la bóveda. El parser TOTP existente valida el contenido antes de devolverlo; no se implementó otro parser de autenticación.

Se reutiliza `png` 0.18.1, ya presente en el árbol Tauri, junto a `quircs` 0.10.3. `qrcode` 0.14.1 sin características predeterminadas se usa únicamente para generar fixtures sintéticos en las pruebas, sin su backend de imágenes. Se prefirió una versión con documentación construida correctamente frente a asumir compatibilidad con la versión más reciente. No se afirma que estas bibliotecas hayan recibido una auditoría independiente específica de EYRAX.

Referencias primarias consultadas: [quircs](https://docs.rs/quircs/0.10.3/quircs/), [Decoder PNG](https://docs.rs/png/0.18.1/png/struct.Decoder.html), [Reader PNG](https://docs.rs/png/0.18.1/png/struct.Reader.html) y [generador de fixtures qrcode](https://docs.rs/qrcode/0.14.1/qrcode/).

## Límites y privacidad

- Archivo regular de hasta 2 MiB, lectura acotada incluso si cambia su tamaño durante la lectura.
- Hasta 2048 píxeles por eje y 1 000 000 de píxeles en total; validación antes del buffer de salida.
- PNG estático; rechaza APNG, imágenes sin código y varios códigos aunque repitan el mismo texto.
- Soporta gris, RGB, transparencia sobre fondo blanco, paleta y conversión de 16 a 8 bits mediante la biblioteca PNG.
- Contenido UTF-8 de hasta 4096 bytes y URI TOTP compatible. Errores genéricos sin reflejar ruta ni secreto.
- Fuente sin cambios; buffers propios de archivo, píxeles y payload se borran al liberarse. No se garantiza borrado de los buffers internos de las bibliotecas ni ausencia de copias del sistema operativo.

El límite interno PNG de 8 MiB es de mejor esfuerzo para sus buffers, no una cota garantizada de toda la memoria del proceso. El reconocimiento QR también requiere memoria. No se admite JPEG ni se midió rendimiento con capturas de cámara, ruido o fotos de pantallas reales.

## Pruebas efectivamente realizadas

La prueba positiva falló primero con la implementación vacía: `work/qr-png-red.log`, tres negativas aprobadas y una positiva fallida. Después de implementar:

- **6/6 pruebas QR aprobadas**, 0,16 s: lectura y conservación del PNG; contenido no TOTP/proveedor contradictorio; imagen blanca; varios códigos; archivo ausente, inválido, truncado y excesivo; variantes PNG y rechazo de animación.
- **14/14 pruebas de sesión aprobadas con `qr` habilitado**, 55,06 s: recuperaciones, aprobación, importación, privacidad, auditoría y persistencia existentes. Registro `work/qr-png-session-regression.log`.
- Clippy de todos los destinos de la sesión con `qr`, avisos tratados como errores: aprobado. Formato aplicado.
- Árbol normal de `eyrax-mobile` comprobado: no incorpora png, quircs ni el generador de fixtures. La función queda desactivada por defecto. Registro `work/qr-png-mobile-tree.txt`.
- Resolución de dependencias Tauri para Windows comprobada sin conexión y sin cambiar su lockfile. El primer intento sin filtro de plataforma requirió un paquete ajeno a Windows; se conservó el diagnóstico y se corrigió el alcance.

Registros: `work/qr-png-final-tests.log`, `qr-png-clippy.log`, `qr-png-checks.json` y `qr-png-regression-result.json`.

## Dependencias y mapa

Se actualizó la base de RustSec al commit `7720381ba9643c278c87f0a39c94c5e129d1522d`. Cargo Audit de ambos lockfiles terminó con cero vulnerabilidades conocidas. Conserva un aviso informativo en el workspace y tres en Tauri. La primera ejecución usó una caché de registro incorrecta y dejó incompleta la comprobación de paquetes retirados; se repitió con `CARGO_HOME` de la tarea y terminó sin esos errores. Resultados finales: `work/qr-png-audit-root-final.json`, `qr-png-audit-tauri-final.json` y `qr-png-audit-final-result.json`.

Graphify actualizado localmente en modo solo código, sin backend IA: **2445 nodos, 5319 relaciones y 149 comunidades**. Registro `work/qr-png-graphify.log`.

## Integración pendiente

Este componente aún no está habilitado en el cliente Tauri ni conectado al selector de imágenes o a la revisión manual del formulario. No se distribuyó otro ZIP de escritorio ni se cambió el APK 0.1.11 del teléfono. El próximo paso es conectar la selección nativa, el descarte y la revisión de la configuración antes de guardarla; no debe aplicarse automáticamente un QR leído. Cámara, Android, JPEG y pruebas con proveedores o dispositivos reales siguen pendientes.
