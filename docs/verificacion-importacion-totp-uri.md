# Importación TOTP: validación de metadatos · 3 de diciembre de 2026

## Cambio

El importador JSON compartido aceptaba `issuer` repetido y no cotejaba el proveedor de la etiqueta con el parámetro. La regresión se reprodujo antes de corregir el parser. Ahora rechaza proveedores contradictorios, parámetros duplicados incluso si el nombre viene codificado, escapes incompletos, UTF-8 inválido, controles ocultos, etiquetas vacías y etiquetas con varios separadores de proveedor.

Decodifica componentes con escapes porcentuales de RFC 3986; conserva el signo `+` literal. Acepta separadores `:` y `%3A`, espacios codificados y cuentas sin prefijo. Si existen ambos proveedores, deben coincidir exactamente. Los textos temporales decodificados se mantienen en contenedores con borrado al liberar. No se incorporó otra dependencia.

Referencia primaria consultada: [Google Authenticator · Key URI Format](https://github.com/google/google-authenticator/wiki/Key-Uri-Format). Copia documental local en `work/totp-key-uri-format.md`. Se conserva el perfil de seguridad de EYRAX: semillas de 16 a 128 bytes, SHA1/SHA256/SHA512, 6 u 8 dígitos y periodos de 15/30/60 segundos. Esta compatibilidad es limitada; no se afirma admitir todo URI de cualquier proveedor.

Un TOTP incompatible se cuenta como «por revisar», conservando la credencial importada. Los metadatos de cuenta/proveedor se validan, pero no se añaden nuevos campos persistentes ni una comparación automática contra el sitio web de la entrada. El JSON original permanece en su ubicación; no se elimina.

## Verificación

- Regresión reproducida: fallo esperado en `totp-uri-red-current.log`.
- Suite completa de `eyrax-vault`: **58 aprobadas**, ninguna fallida; una prueba de integración ASP.NET/PostgreSQL permanece excluida porque requiere su entorno específico. Incluye vectores RFC 6238, persistencia cifrada y la nueva importación con un TOTP válido y uno ambiguo.
- Prueba de importación de `eyrax-desktop-session`: **1 aprobada**. Verifica atomicidad, conservación de sesión en fallo y adopción de nueva bóveda.
- Análisis Clippy de todos los destinos del motor, con avisos tratados como errores: aprobado. Formato Rust aplicado.
- Ejecutable CLI compilado y ejecutado: dos credenciales ficticias, un TOTP importado y uno por revisar. El segundo intento con el mismo destino falló y el SHA-256 de la bóveda permaneció idéntico. Evidencia: `work/totp-uri-cli-result.json`.
- Cliente Tauri compilado con el empaquetador GNU; manifiesto único y contexto de activación Windows válido.
- Suite Tauri tras integrar el parser: **23 aprobadas**, ninguna fallida, 12,76 s; registro `work/totp-uri-tauri-tests.log`.
- Mapa Graphify actualizado localmente en modo solo código, sin proveedor de IA: **2386 nodos, 5211 relaciones y 138 comunidades**.

Los registros están en `work/totp-uri-vault-final.log`, `totp-uri-session.log`, `totp-uri-clippy.log`, `totp-uri-build.log` y `totp-uri-graphify.log`. La evidencia de entrega enumera los hashes de las entradas del paquete. La verificación de la interfaz de creación y reapertura del hito anterior está en [su informe](verificacion-creacion-boveda.md); no se atribuye ese recorrido al nuevo binario sin repetirlo.

## Límites

Esta corrección endurece el parser ya utilizado por la importación JSON. No implementa todavía lectura de cámara, decodificación QR ni importación otpauth desde el formulario TOTP. No se actualizó el APK Android. Solo se usaron datos sintéticos; la beta sigue experimental y requiere auditoría independiente antes de usar credenciales reales.
