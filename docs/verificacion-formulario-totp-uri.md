# Configuración TOTP desde la interfaz · 3 de diciembre de 2026

## Resultado

En Configurar TOTP se añadió «Pegar configuración TOTP». El texto otpauth permanece oculto y se revisa localmente en Rust. La respuesta de revisión contiene cuenta, proveedor, algoritmo, dígitos y periodo; no contiene la semilla. Revisar no modifica la bóveda. Guardar exige confirmación explícita y vuelve a validar el texto en el motor.

| Antes | Después | Motivo |
|---|---|---|
| Solo semilla y parámetros manuales | Alternativa para pegar texto otpauth | Evitar transcripción manual de parámetros |
| Sin revisión de cuenta/proveedor para URI | Revisión visible sin revelar semilla | Comprobar a qué entrada corresponde |
| Sin estado de aprobación para importación | Casilla obligatoria tras revisar | Mantener decisión manual |
| Respuestas tardías podían ser una fuente de estado obsoleto | Edición/cierre invalidan la revisión pendiente | Evitar reaparecer con una aprobación anterior |

La revisión queda ligada a la entrada escogida al abrir el diálogo. Cambiar el texto borra metadatos y desmarca la casilla. Cerrar limpia el campo y las referencias de la interfaz; JavaScript/WebView no permiten garantizar borrado físico de sus copias de memoria. Los metadatos se insertan como texto, nunca HTML.

El motor reutiliza el [parser endurecido del importador](verificacion-importacion-totp-uri.md). No hay una segunda implementación JavaScript del protocolo ni nuevas dependencias.

## Verificaciones realizadas

- Motor `eyrax-vault`: **58 aprobadas**, cero fallidas; una integración ASP.NET/PostgreSQL excluida por requerir su entorno.
- Sesión de escritorio: **14 aprobadas**, cero fallidas, 45,46 s. Incluye revisión sin cambio de revisión, rechazo sin confirmación, error sin mutación, cálculo RFC conocido, guardado/reapertura y rechazo de sesión bloqueada o entrada ausente.
- Tauri: **24 aprobadas**, cero fallidas, 13,25 s. La prueba IPC comprueba respuesta sin semilla, confirmación obligatoria y rechazo de campos extra. Después se añadió un mensaje específico a la confirmación TOTP; la compilación distribuida y la prueba gráfica usan ese mensaje actualizado.
- Interacción del formulario en Node VM, sin navegador: **3 aprobadas**. Aprobación ligada a entrada, texto sin HTML, edición que invalida y respuesta tardía tras cierre/edición.
- Sintaxis JavaScript aprobada; formato Rust aplicado; Clippy de motor/sesión en todos sus destinos con avisos como errores: aprobado.
- Empaquetador GNU ejecutado; manifiesto Windows y contexto de activación válidos.

En la ventana real se abrió una copia ficticia de dos entradas. Se seleccionó la entrada sin TOTP y se pegó un URI con semilla pública de RFC. La revisión mostró alice / Example / SHA-1 / 6 / 30 segundos. Guardar permaneció desactivado antes de marcar la casilla. Tras confirmar, la entrada pasó a Configurado y revisión 4 con cambios pendientes. Guardar copia terminó en «Revisión 4 · Archivo guardado». Se comprobó en disco `work/totp-form-data-529bbd55d7634eb68bded8f3e643060e/copia.eyrax`, de 770 bytes, conservando `test.eyrax` separado. El selector conservó el nombre predeterminado copia; no se atribuye el nombre inicialmente intentado al archivo real. La aplicación se cerró al terminar. No se guardaron capturas como entregables.

Los registros están en `work/totp-form-vault-tests.log`, `totp-form-session-final.log`, `totp-form-tauri-tests.log`, `totp-form-renderer-tests.log`, `totp-form-clippy.log` y `totp-form-build.log`. El mapa se actualizó localmente: **2402 nodos, 5248 relaciones y 133 comunidades**, en modo solo código y sin backend IA.

## Uso y límites

Selecciona una entrada → Configurar TOTP → Pegar configuración TOTP → Revisar configuración → comprueba cuenta/proveedor → marca la casilla → Guardar configuración → Guardar copia de la bóveda.

Esta entrega acepta el texto otpauth; no decodifica todavía imágenes QR ni usa cámara. Android conserva su APK anterior. La prueba gráfica no repitió el ciclo de reapertura del archivo nuevo ni validó un sitio real; la persistencia y el código RFC se comprobaron en pruebas del motor. Beta experimental GNU, solo datos ficticios; sin auditoría criptográfica independiente ni participación de Gemini.
