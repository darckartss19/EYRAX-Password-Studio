# Administración de dispositivos en Tauri · 2026-11-19

Incremento realizado en solitario con Ponytail, ECC, seguridad, UI/UX Pro Max, Emil y Graphify. No completa la beta.

## Cambio

Dispositivos permite autorizar o revocar un UUID contra el servidor HTTPS elegido, usando un token temporal administrativo. El puente reutiliza SyncClient y comparte la validación de origen/token con los flujos de transferencia. Valida UUID canónico no nulo; no admite un propietario suministrado por el frontend. La API existente exige el permiso `manage_devices` y su configuración administrativa.

El token se introduce oculto y se limpia al enviar/cerrar. No se persiste. Revocar exige confirmación en el formulario y el backend vuelve a comprobarla antes de contactar al servidor. La ayuda aclara que revocar no borra copias ni cambia claves ya entregadas. La respuesta solo indica éxito tras el código esperado: 201 para alta o 204 para revocación. No modifica entradas o revisión local ni entrega claves.

La ventana funciona por UUID, sin listado de dispositivos. No crea paquetes y no añade inicio de sesión de producción. Un fallo de transporte puede dejar incierto el resultado remoto; no se presenta como una revocación o autorización confirmada.

## Verificación realizada

| Comprobación | Resultado observado |
| --- | --- |
| Nueva prueba antes de implementar DeviceAccess | Falló por tipo y variante de confirmación inexistentes |
| `cargo test --locked -p eyrax-desktop-session device_` | 2 pasadas: entradas inválidas y confirmación obligatoria; TLS real local con POST/DELETE, cabecera Bearer sintética, 201/204 y propagación de 403/409/404 |
| `cargo test --locked -p eyrax-desktop-session sync:: -- --test-threads=1` | 6 pasadas; incluye regresiones de descarga autenticada, rechazo de cambios locales, envío recuperable e identidad de bytes tras reinicio |
| Suite Tauri MockRuntime | 12 pasadas; nueva prueba rechaza owner_id extra y revocación no confirmada, conservando íntegra la respuesta de lista antes/después |
| Renderer Edge con IPC simulado | Pasó; revocación bloqueada sin casilla, error 403 con token limpiado, revocación y alta exitosas, reinicio del formulario y entrada local conservada |
| `node --check apps/tauri/ui/app.js` | Pasó |
| Clippy workspace todos los targets/features, `-D warnings` | Pasó |
| Clippy Tauri todos los targets, `-D warnings` | Pasó |
| Formato Rust en ambos manifiestos | Ejecutado |
| Compilación GNU | Pasó con advertencia conocida `.rsrc merge failure: multiple non-default manifests` |
| Grafo de features de producción Tauri | No habilita sync-local-test |
| Graphify local code-only, backend none | 1087 nodos, 2061 relaciones y 63 comunidades |

Las 2 pruebas de dispositivo están incluidas en las 6 del módulo, no son ocho pruebas únicas. Junto con las 12 Tauri son 18 pruebas Rust distintas ejecutadas para este incremento. No se repitió la suite completa del workspace ni ASP.NET/PostgreSQL. El fixture TLS simula respuestas del servidor: prueba transporte y cliente, no vuelve a certificar la autorización real de la API. No se midió cobertura ni se hizo una auditoría externa nueva.

El ZIP extraído en carpeta nueva arrancó con título `EYRAX Password Studio · Pruebas`; se solicitó cierre normal. No demuestra el recorrido de administración dentro de WebView2 real. La captura renderer-dispositivos-edge.png usa IPC simulado. Todos los tokens, certificados y datos de prueba son ficticios; no se contactó un servidor o cuenta de producción.

## Entrega

`../../EYRAX-tauri-dispositivos-gnu-windows-x64.zip`. Extraer los archivos juntos y ejecutar `EYRAX-Tauri.exe`.

SHA-256: `2A20350A812CA241426D810B68FBCADDCCE5B688DAF3FD26168A443E074FA24F`.

## Pendiente

Creación/transferencia de paquetes desde Tauri, listado/verificación de dispositivos, gestión gráfica de conflictos e invitaciones. Falta identidad de producción, recorrido nativo completo, MSVC, cancelación de red y validación entre equipos físicos. Una operación con el mutex ocupado puede retrasar el bloqueo por inactividad. No se garantiza borrado de copias de texto administradas en WebView.

Graphify sigue omitiendo documentos/imágenes por code-only y SQL por falta de tree_sitter_sql. Android, passkeys, extensión Opera/GX y validación operativa continúan pendientes. Usar únicamente datos ficticios durante el desarrollo.
