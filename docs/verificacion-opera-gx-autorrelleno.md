# Autorrelleno instalado en Opera GX

Resultado recuperado y comprobado el 21 de noviembre de 2026: **PASS**, 1 prueba de integración, 0 fallos, 13,72 segundos.

Prueba: `crates/desktop-session/tests/opera_installed_fill.rs`, ejecutada con `extensions/browser/test_opera_fill.py`. Evidencia local: `work/opera-installed-fill.log` y `work/opera-fill-1b39d663-4109-4988-85af-de1012abca7d/result.json`, relativos a la carpeta de trabajo principal.

## Alcance demostrado

- Extensión instalada en perfil aislado de Opera GX, con APIs reales del navegador, host nativo real y canal mTLS hacia Session.
- El permiso inicial se obtuvo invocando la acción de la extensión mediante el protocolo oficial DevTools `Extensions.triggerAction`.
- Solicitud de aprobación recibida por el propietario; aprobación emitida por el fixture Rust con identificador nuevo; recogida y relleno de usuario y contraseña ficticios en el documento autorizado.
- Sin envío del formulario: cero submits. Campos de control con nombres `getAttribute` y `elements` no impidieron el relleno.
- Documento anterior rechazado tras recargar, antes del vencimiento del contexto original.
- Permiso de acceso revocado al navegar hacia otro origen; contraseña del nuevo documento vacía.
- Registro temporal del host retirado. Una comprobación posterior confirmó ausencia de la clave exacta en HKCU/HKLM, vistas de 32 y 64 bits.

## Límites

Opera se ejecutó sin ventana visible, con sitios HTTPS sintéticos interceptados y datos ficticios. La autorización del propietario se ejercitó desde Rust; este ensayo no acredita un clic manual combinado en la interfaz Tauri, foco físico continuo, sitios externos, Opera estándar ni un instalador de producción. La beta completa y la habilitación para credenciales reales siguen pendientes.

Los paquetes existentes no se reconstruyeron para este registro: se recuperaron resultados y se documentó evidencia ya producida.
