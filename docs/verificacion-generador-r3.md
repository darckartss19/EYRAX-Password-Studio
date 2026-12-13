# Generador: cancelación y aprobación manual

Paquete: `EYRAX-beta-generador-r3-windows-x64.zip`.
SHA-256: `D1A4DF2720414B596CAE3D855AD6BB4BDDE09A53F30FAC3C7C873506187E8E61`.

| Antes | Después | Motivo |
| --- | --- | --- |
| Cerrar la propuesta abría la confirmación de cambio | Cancelar, Enter o cerrar descarta directamente; Continuar permite pasar a la confirmación | Respetar la intención de cancelar y exigir aprobación explícita |

Se reprodujo la regresión con el paquete r2: la prueba falló con «Cancelar la propuesta abrió otra confirmación». Tras el cambio, la compilación optimizada con advertencias tratadas como errores y la prueba automatizada de formularios Windows terminaron con código 0.

La prueba comprueba propuesta oculta de 20 caracteres alfanuméricos y tres referencias; cancelación sin cambio de clave; Continuar seguido de cancelar; y Continuar seguido de confirmar, verificando la contraseña resultante mediante el motor. También pasaron los recorridos existentes de consulta, edición, cambio manual, guardado y reapertura, búsqueda, bloqueo, recuperación, tiempo límite del auxiliar, importación, TOTP y auditoría local.

Reproducción: compilar con `apps/desktop/build-windows.ps1 -WorkDirectory <work> -Archive <nuevo.zip> -Optimized`, extraer el paquete y ejecutar `apps/desktop/test-add-login-dialog.ps1 -Distribution <carpeta>` con Windows PowerShell en modo STA. El entorno requiere las herramientas Rust configuradas en PATH.

No se midió cobertura global ni se repitieron pruebas de API o dispositivos físicos en esta entrega. La beta sigue incompleta; utilizar datos ficticios.
