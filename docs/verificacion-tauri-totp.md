# TOTP en Tauri: configuración y código temporal

Paquete: `EYRAX-tauri-totp-gnu-windows-x64.zip`.
SHA-256: `FF74C7C3A033E27C9EC42E8DA07EE03C9259F5F54B0222A057665FE509AC82D0`.

## Implementación

El puente configura TOTP desde Base32, consulta códigos y retira la configuración. Usa el motor existente: SHA-1/SHA-256/SHA-512, seis u ocho dígitos y periodos de 15/30/60 segundos. La semilla se conserva cifrada dentro de la entrada. La lista incluye únicamente un booleano de configuración. Ni la consulta de códigos ni las listas devuelven la semilla.

El handler obtiene la hora del equipo; la solicitud IPC no admite timestamp. Responde con el código seleccionado y la fecha Unix de vencimiento. La interfaz muestra el código oculto, permite mostrarlo, lo limpia al vencer o cerrar y solo consulta otro tras Actualizar. El contador depende del reloj del equipo y no comprueba el reloj del proveedor. Retirar TOTP exige confirmación y no cambia la autenticación del sitio. Configurar y retirar marcan cambios pendientes; consultar no incrementa la revisión.

También se corrigió el estado Procesando de consultas sin mutación: cuando terminan se recupera el estado de la bóveda.

| Antes | Después | Motivo |
| --- | --- | --- |
| Sin TOTP en Tauri | Semilla oculta y parámetros explícitos | Importar la configuración de un proveedor compatible |
| Sin presentación del vencimiento | Código oculto, contador y limpieza al vencer | Evitar mantener un código obsoleto visible |
| Retirada sin interfaz | Confirmación con alcance local explícito | No confundirla con desactivar TOTP en el sitio |

## Pruebas ejecutadas

- La prueba del puente se escribió primero: falló por ausencia de API y presencia TOTP en el resumen.
- Una prueba del puente pasó: configuración inválida sin cambiar revisión, semilla ausente en resumen, código RFC de referencia, consulta sin mutación, archivo cifrado guardado/abierto, bloqueo y retirada.
- Cinco pruebas existentes del motor TOTP pasaron: vectores RFC, algoritmos, dígitos, Base32, periodos y persistencia. El vector SHA-1 a tiempo Unix 59 devuelve 94287082, conforme al [apéndice B del RFC 6238](https://www.rfc-editor.org/rfc/rfc6238.html#appendix-B).
- Cuatro pruebas del paquete Tauri pasaron mediante MockRuntime con handler real. La nueva comprueba configuración sin semilla en la respuesta, rechazo de un timestamp suministrado por el frontend, código de ocho dígitos, vencimiento en un límite de 30 segundos, revisión sin cambios al consultar y rechazo después de retirar. Se mantuvieron las pruebas de permisos y de otros comandos.
- Clippy del workspace con todos los objetivos/funciones y del paquete Tauri con todos los objetivos, advertencias como errores: código 0. Formato Rust y sintaxis JavaScript comprobados.
- Prueba Edge del renderizador con IPC simulado: pasada. Cubre error de semilla y limpieza del campo, configuración, máscara, título de la entrada, vencimiento, actualización explícita, cierre, retirada cancelada/confirmada y recuperación del estado después de consultar. También pasaron los recorridos anteriores del renderizador.
- Captura `apps/tauri/design/renderer-totp-edge.png` inspeccionada; representa IPC simulado.
- Compilación GNU: código 0. Se mantiene la advertencia `.rsrc merge failure: multiple non-default manifests` y la distribución MSVC pendiente.
- ZIP extraído en carpeta nueva: proceso vivo y ventana «EYRAX Password Studio · Pruebas» tras tres segundos; cierre normal solicitado. Incluye WebView2Loader.dll junto al ejecutable. Comprueba arranque, no el recorrido TOTP completo en WebView2.
- Graphify local sin LLM actualizado: 998 nodos, 1879 relaciones. SQL sigue sin símbolos por faltar tree_sitter_sql.

## Pendiente y límites

Recorrido nativo completo, validación con proveedores y dispositivos físicos, importación QR/otpauth desde este formulario y passkeys. No se midió cobertura global ni se repitieron la API/PostgreSQL o todas las pruebas del motor. El cliente Tauri sigue necesitando sincronización, importación y compartición gráfica; el alcance completo permanece en estado-beta.md. No se garantiza borrado de las copias administradas de secretos en JavaScript/WebView. Utilizar datos ficticios.
