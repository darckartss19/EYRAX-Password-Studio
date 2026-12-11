# ADR 0006 · Frontend y persistencia de la beta local

Fecha: 2026-12-11. Estado: aceptada para los incrementos de beta experimental; persistencia definitiva y aceptación de beta pendientes.

## Contexto

El diseño inicial enumera React/TypeScript y una futura migración a SQLite. El cliente Tauri existente carga `apps/tauri/ui` (HTML, CSS y JavaScript) y usa `eyrax-desktop-session` sobre instantáneas cifradas `.eyrax`. Ninguna de las dos tecnologías planeadas acredita una implementación actual. Reescribir ambos lados mientras se cierran fallos de recuperación añadiría cambios ajenos al fallo observado.

## Decisión

Conservar el frontend existente durante el cierre de la beta local. Los cambios funcionales pasan por el comando `dispatch` de la ventana local `main`, su capacidad limitada y los contratos de Rust; no se incorpora otro motor de bóveda al navegador. La política CSP existente conserva el contenido local y el IPC previsto. Esta decisión no es una evaluación completa de todos los usos de DOM ni una aprobación de seguridad de la WebView.

Conservar el formato actual y su publicación en una ruta nueva. `Session::create` escribe antes de establecer la sesión; `Session::save` invoca `Vault::save_new` y solo quita el estado de cambios pendientes si la escritura termina con éxito. C06 verifica bytes cifrados antes de publicar sin reemplazo. No transformar silenciosamente Guardar en reemplazar el archivo original, ni llamar a SQLite una dependencia implementada.

La suspensión conserva en memoria una instantánea cifrada; **no es guardado durable**. Al terminar el proceso se pierden esos cambios no guardados. La selección de varias bóvedas no debe permitir que una sesión abierta o suspendida se sustituya sin resolver sus cambios; el contrato actual rechaza `create/open` con `AlreadyOpen` en ambos estados. La aprobación de una propuesta y el guardado son operaciones distintas.

## Migración y reversibilidad

La persistencia definitiva permanece en T06. Antes de cambiarla debe existir otra decisión con prueba de recuperación y concurrencia. SQLite es una alternativa, no una promesa de cifrado automático ni recuperación por sí sola. La decisión futura debe especificar qué bytes y metadatos quedan fuera del cifrado, claves, transacciones, límites y compatibilidad con Android/respaldos.

Cualquier migración debe leer sin modificar el original, autenticar y validar el formato, producir un destino nuevo, verificar su reapertura y comparar los datos semánticos antes de ofrecerlo como sustituto. Cancelación, frase errónea, destino existente o fallo conservan el original. Mantener un camino para reabrir el formato anterior durante la ventana de compatibilidad declarada; no escribir datos nuevos incompatibles bajo el mismo identificador de formato. Los ensayos usarán datos ficticios.

## Alternativas y consecuencias

- React/TypeScript ahora: posible para una necesidad concreta de mantenimiento, pero requiere migración de controles, foco, permisos y pruebas; no resuelve la persistencia. Se difiere la reescritura general.
- SQLite ahora: exige diseñar y probar una nueva frontera de persistencia y cifrado. Se difiere hasta la decisión y pruebas de T06.
- Instantáneas actuales: permiten conservar contratos y restaurar copias, pero requieren rutas nuevas, gestión explícita de cambios y pruebas de fallos. No acreditan cortes eléctricos ni USB físico.

Esta ADR aclara el alcance de ADR 0001/0002 y los planes iniciales; conserva las decisiones criptográficas de ADR 0002. No declara cerrados CRUD, sesiones múltiples, recuperación física o la beta.

## Evidencia

Inspección de `apps/tauri/src-tauri/tauri.conf.json`, `capabilities/local-vault.json`, `src/main.rs`, `apps/tauri/ui/app.js` y `crates/desktop-session/src/lib.rs`. Véanse [C06](../verificacion-escritura-verificada.md), [C07](../verificacion-terminacion-escritor.md) y [C08](../verificacion-linea-base-C08.md) para pruebas previas y límites. Esta decisión documental no cambia comportamiento ni vuelve a ejecutar esas baterías.
