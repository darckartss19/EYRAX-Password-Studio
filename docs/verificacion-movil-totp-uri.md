# Motor móvil: revisión e importación TOTP por URI

Fecha: 6 de diciembre de 2026. Implementación de motor y contrato Kotlin; interfaz Android pendiente.

## Cambio

`MobileVault` exporta `review_totp_uri` y `configure_totp_uri` mediante UniFFI. Ambas reciben bytes UTF-8 temporales que Rust mantiene en un contenedor con borrado al liberar. Reutilizan la validación de la sesión de escritorio: perfiles TOTP compatibles, codificación válida, parámetros únicos y proveedor consistente.

La revisión devuelve únicamente cuenta, proveedor, algoritmo, dígitos y periodo; no incluye un campo de semilla o URI. No modifica la revisión de la bóveda. Al ser una operación manual sí registra actividad de la sesión. Los textos de cuenta/proveedor siguen siendo metadatos aportados por el origen y deben revisarse antes de guardar.

Guardar requiere confirmación explícita, sesión disponible y entrada activa. Si hay una propuesta de contraseña pendiente, se rechaza sin descartarla ni cambiar la contraseña vigente. El URI no se guarda como texto de configuración; se conserva el formato cifrado existente de TOTP.

## Pruebas realizadas

- Pruebas nuevas compiladas antes de implementar: fallo por métodos aún inexistentes, conservado en `work/mobile-uri-red.log`.
- Suite completa Rust de `eyrax-mobile`: **23 aprobadas**, cero fallidas. Incluye revisión sin mutación, rechazo sin aprobación, perfil/UTF-8/tamaño inválidos, entrada ausente, bloqueo, persistencia y código público RFC tras reabrir, y conservación de propuesta pendiente.
- Clippy de todos los destinos móviles con avisos como errores: aprobado. Formato Rust aplicado.
- Enlaces Kotlin regenerados con la biblioteca real actualizada. Suite Kotlin: **15 aprobadas**, sin omisiones: 8 contra Rust real, 2 de navegación/búsqueda, 2 de vencimiento TOTP y 3 de frase maestra. La prueba URI comprueba datos revisados, confirmación, UTF-8 inválido, guardado y reapertura. Gradle terminó en 2 min 6 s.

Registros locales: `work/mobile-uri-tests.log`, `mobile-uri-clippy.log`, `mobile-uri-checks.json` y `mobile-uri-kotlin-tests.log`. La prueba Kotlin utiliza JNA contra la biblioteca Windows compilada; no se presenta como ejecución Android ni prueba de teléfono físico.

## Distribución y límites

No se cambió la interfaz ni se reconstruyó el APK Android 0.1.11; el archivo del teléfono y su firma permanecen iguales. Las nuevas funciones aún no están disponibles en esa aplicación instalada. Para incorporarlas se deben reconstruir juntos los enlaces y bibliotecas Android de ambas arquitecturas mediante el empaquetador, probar la interfaz y distribuir un APK nuevo.

Tampoco se añadió un lector PNG al motor móvil: la característica QR de la sesión continúa desactivada por defecto. La lectura de cámara/QR y la revisión visual siguen pendientes. Los buffers administrados de Kotlin/JNA no tienen garantía de borrado físico; el llamador debe limpiar los arrays que controla. Solo se usaron datos ficticios y semillas públicas.

El incremento se mantendrá en la rama de integración de GitLab. El [ADR de distribución](adr/0005-gitlab-actualizaciones.md) distingue el repositorio configurado del autoactualizador todavía pendiente.
