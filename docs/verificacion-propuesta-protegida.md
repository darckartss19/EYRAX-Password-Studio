# Propuesta protegida durante una pausa — motor y sesión

Actualización posterior: la operación ya se integró y probó en [Android 0.1.1 local](verificacion-android-propuesta-recuperable.md). Los resultados y pendientes de este documento describen el incremento previo del motor.

Se añadió un formato cifrado de sesión que reúne la bóveda y su propuesta pendiente. Reutiliza el cifrado autenticado y la clave protegida por la frase maestra del motor existente; no añade dependencias criptográficas. Solo se mantiene en memoria. Este formato no se acepta como un archivo normal de bóveda ni como un paquete de sincronización.

La propuesta conserva entrada, revisión y reglas del generador. Al reabrir, ambas reciben una identidad de sesión nueva. Recuperar la sesión no cambia la contraseña vigente: se necesita una confirmación posterior. La frase incorrecta o un paquete alterado no consumen la sesión protegida.

`Session::suspend_preserving_proposal` es una operación explícita nueva. La suspensión normal por inactividad sigue descartando propuestas y el bloqueo explícito elimina toda la sesión. Los clientes existentes conservan su comportamiento.

## Evidencia

- Regresión de los paquetes `eyrax-vault`, `eyrax-desktop-session` y `eyrax-mobile`: **115 pruebas aprobadas, 0 fallos y 7 omitidas**. Las omitidas necesitan los entornos específicos de API/PostgreSQL, extensión y Opera; no se atribuyen resultados a esos recorridos en este incremento.
- Las dos pruebas nuevas del formato también se repitieron sobre el código final: **2 aprobadas**, registro `work/protected-proposal-final.log`. La prueba específica de sesión pasó: **1 aprobada**.
- Formato de Cargo y Clippy de los tres paquetes con todos los targets y advertencias tratadas como errores: aprobados.
- `crates/vault/tests/protected_proposal.rs`: dos pruebas con el motor real. Comprueban cifrado sin contraseña visible, frase incorrecta, alteración, rechazo como bóveda normal, propuestas ajenas y obsoletas, sesión sin propuesta y reglas aplicadas únicamente tras confirmar.
- `crates/desktop-session/tests/session.rs`: nueva prueba de protección, autenticación, confirmación, descarte y bloqueo de una propuesta recuperada.
- Registros locales en `work/protected-proposal-green.log`, `work/protected-session-green.log`, `work/protected-session-regression.log` y `work/protected-session-clippy.log`, relativos a la carpeta de trabajo exterior al repositorio.
- El primer intento de pruebas falló al compilar por las operaciones nuevas ausentes; también se corrigió el nombre de un accesor usado inicialmente por la prueba. El registro se conserva en `work/protected-proposal-red.log`. La regresión de sesión se reprodujo por la operación ausente en `work/protected-session-red.log`.
- Mapa local actualizado sin servicios externos: 2059 nodos, 4304 relaciones y 119 comunidades. Registro `work/graphify-protected-session.log`.

## Integración pendiente

Este incremento prepara el motor; **todavía no cambia el APK Android distribuido**. Falta conectar la operación móvil, mostrar la propuesta recuperada con entrada y revisión, exigir de nuevo la aprobación y verificar el cambio entre aplicaciones en el emulador. El APK local anterior continúa indicando que descarta propuestas al salir. No usar credenciales reales.

La conservación es temporal dentro del proceso, no una recuperación tras finalizarlo. Tampoco demuestra que un proveedor externo haya aceptado una contraseña: esa comprobación sigue siendo responsabilidad de la confirmación manual del propietario.

## Límites de confianza

El paquete contiene secretos y solo permanece cifrado durante la pausa. Su autenticidad se verifica antes de interpretar los datos; comparte el límite de tamaño de la bóveda. La revisión, la entrada y las reglas viajan dentro del mismo paquete autenticado, evitando recuperar una propuesta separada sobre una bóveda distinta. Una identidad nueva al reabrir impide reutilizar objetos de propuesta de otra reanudación.

La operación nueva no es una autorización para cambiar credenciales. Android tendrá que presentar la entrada y volver a pedir confirmación explícita después de autenticar. Los buffers temporales de texto se borran al liberarlos en Rust; esto no garantiza borrado físico de todas las copias del sistema ni resistencia a un proceso comprometido.
