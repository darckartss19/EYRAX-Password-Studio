# Preparación aislada del host — 21 de noviembre de 2026

Se corrigió `extensions/browser/prepare-host.ps1`: el ejecutable autorizado para un ID concreto ahora se compila en `target/extension-hosts/ID`, separado del ejecutable normal. El manifiesto sigue apuntando a la copia preparada en el destino solicitado. No se realiza registro permanente.

## Verificación realizada

- `test_prepare_host.ps1`: falló antes del cambio por falta de aislamiento; pasó después. Simula Cargo y comprueba carpeta separada, origen exacto, manifiesto y ejecutable, restauración del entorno en éxito/fallo y ausencia de entrega cuando falla la compilación. No sustituye una compilación real.
- Compilación real con Cargo offline y dependencias bloqueadas: PASS, 31,05 segundos. Registro: `work/prepare-host-real.log`.
- Integración real `opera_installed_fill`: PASS, 1 prueba, 0 fallos, 13,32 segundos. Registro: `work/opera-isolated-host-fill.log`.
- Resultado y recibo: `work/opera-fill-f6ee0fef-920c-42f5-9b63-5352f2f5ac75/`. Confirman APIs reales, cero envíos, rechazo de documento anterior, revocación entre orígenes y retirada del registro temporal. Auditoría posterior: clave ausente en HKCU/HKLM, vistas 32/64.
- Graphify actualizado localmente: 1545 nodos, 3092 relaciones y 84 comunidades; sin proveedor de IA externo.

Las rutas `work/` son relativas a la carpeta principal de trabajo. SHA256 del nuevo host preparado: `E1EC39CB448877114F41B1B2D879191D41BBD314250376C82A1E47B4BD5114C6`.

La prueba de navegador usa datos ficticios, HTTPS sintético, Opera GX sin ventana visible, acción invocada por DevTools y aprobación desde el fixture Rust. No acredita instalación para usuarios finales, aprobación manual combinada en Tauri ni beta completa. No se reconstruyeron los ZIP publicados anteriormente.
