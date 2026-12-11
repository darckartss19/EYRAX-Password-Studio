# Paquetes de sincronización en Tauri · 2026-11-19

Incremento realizado en solitario con Ponytail, ECC, seguridad, UI/UX Pro Max, Emil y Graphify. La beta completa sigue abierta.

## Implementación

Paquetes de sincronización añade dos operaciones sin red, con bóveda abierta:

- Crear clave para una bóveda remota nueva: genera la clave en Rust y prepara un `.eyrax-key` vinculado al UUID de bóveda/dispositivo. Requiere confirmación explícita en interfaz y backend. Se rechaza si la bóveda local ya tiene checkpoint de sincronización.
- Transferir la clave existente: autentica el paquete y código del dispositivo de origen, conserva la misma clave y crea otro paquete con código nuevo para el destinatario. Los UUID deben corresponder a la misma bóveda remota y al checkpoint local, si existe.

Se reutiliza sync_transfer, sin algoritmo criptográfico o dependencia nuevos. La clave de sincronización no se devuelve al frontend. El código de acceso al paquete sí se muestra bajo acción explícita, inicialmente oculto, con limpieza al cerrar. Debe conservarse separado del archivo: no se guarda en la bóveda ni se ofrece una consulta posterior. El código de origen se limpia al enviar, cerrar o abandonar el modo transferencia.

Los selectores nativos controlan origen y destino. No hay sobrescritura, comunicación de red ni autorización implícita de dispositivos. Preparar paquetes no cambia entradas, revisión o cambios pendientes de la bóveda. El texto diferencia esta entrega de clave para tus dispositivos de Compartir entrada de solo lectura.

Crear una clave nueva no recupera datos cifrados con otra clave. No se comprueba el servidor: la confirmación del usuario es necesaria, pero no prueba que la bóveda remota esté vacía. El checkpoint local impide una sustitución conocida; una copia sin checkpoint no permite conocer todo el estado remoto.

## Verificación efectivamente realizada

| Comprobación | Resultado observado |
| --- | --- |
| Nueva prueba antes de implementar | Falló por métodos/tipos de paquetes inexistentes |
| Prueba específica de paquetes | Pasó: sesión bloqueada, confirmación, código de 64 caracteres, transferencia que mantiene clave con código distinto, dispositivo incorrecto, código incorrecto, destino existente, origen intacto y estado local idéntico |
| `cargo test --locked -p eyrax-desktop-session sync:: -- --test-threads=1` | 7 pasadas; incluye la prueba de paquetes y regresiones de TLS, permisos, descarga, subida e idempotencia. La prueba de subida también comprueba rechazo de clave nueva cuando ya existe checkpoint |
| Suite Tauri MockRuntime | 13 pasadas; paquete nuevo no confirmado, UUID inválido y rutas inyectadas rechazados antes de selectores; lista antes/después idéntica |
| Renderer Edge con IPC simulado | Pasó: confirmación necesaria, cancelación, creación, máscara/Mostrar código, limpieza al cerrar, cambio de modo, código de origen limpiado ante error y transferencia exitosa; no usa localStorage/sessionStorage |
| `node --check apps/tauri/ui/app.js` | Pasó |
| Clippy workspace todos los targets/features, `-D warnings` | Pasó |
| Clippy Tauri todos los targets, `-D warnings` | Pasó |
| Formato Rust en ambos manifiestos | Ejecutado |
| Compilación nativa GNU | Pasó con advertencia conocida `.rsrc merge failure: multiple non-default manifests` |
| Grafo de features de producción Tauri | No habilita sync-local-test |
| Graphify local code-only, backend none | 1102 nodos, 2098 relaciones, 62 comunidades |

Son 20 pruebas Rust distintas del módulo y Tauri; la prueba específica inicial está incluida en las siete, no se suma otra vez. Tras añadir el texto que distingue clave de sincronización y solo lectura se repitieron renderer y compilación. No se repitió toda la suite del motor ni ASP.NET/PostgreSQL. No se midió cobertura ni se realizó una auditoría externa nueva.

El ZIP extraído en carpeta nueva arrancó con título `EYRAX Password Studio · Pruebas`; se solicitó cierre normal. Comprueba proceso/ventana, no el recorrido completo con selectores. La captura renderer-paquetes-edge.png usa IPC simulado; las pruebas del puente sí crean y autentican paquetes cifrados reales con datos ficticios.

## Entrega

`../../EYRAX-tauri-paquetes-gnu-windows-x64.zip`. Extraer todos los archivos juntos y ejecutar `EYRAX-Tauri.exe`.

SHA-256: `AEC167D4EFB43D301D606F891E888EB1A3BEC3C8DDFD828C3E428E444E9D4EE0`.

## Pendiente

Recorrido nativo completo, código perdido o respuesta IPC interrumpida tras crear el paquete, respaldo en otro equipo, gestión de conflictos e invitaciones temporales. El origen se conserva, pero un código nuevo perdido no puede consultarse otra vez; se necesita preparar otro paquete desde un origen válido.

Faltan MSVC, cancelación de operaciones, identidad de producción y pruebas entre equipos físicos. No se garantiza borrado de copias administradas en WebView. Preparar un paquete no revoca una clave anterior ni concede por sí mismo acceso a la API. Graphify sigue omitiendo documentos/imágenes por code-only y SQL por falta de tree_sitter_sql.

Android, passkeys, extensión Opera/GX y validación operativa siguen pendientes. Usar únicamente datos ficticios durante el desarrollo.
