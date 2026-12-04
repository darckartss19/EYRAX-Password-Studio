# Mensajería nativa v1 — solicitudes y recogida aprobada

Estado al 21 de noviembre: experimental. El host admite estado, solicitud/cancelación y recogida de una cuenta aprobada por el propietario en Session. Tauri inicia el puente compartido y lo revoca al cerrar/bloquear/suspender. El host no abre archivos de bóveda ni produce aprobaciones. La función JavaScript de recogida y la acción de relleno de la ventana persistente están conectadas y probadas mediante adaptador; todavía no en una extensión instalada real.

## Transporte

Host: `eyrax-native-host`, construido desde `crates/desktop-session`. stdin/stdout binarios con longitud u32 en orden nativo y cuerpo JSON UTF-8, conforme al [protocolo de Chromium](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging). Límite propio de 16384 bytes por mensaje, longitud cero rechazada. EOF entre mensajes termina normalmente; cabecera o cuerpo incompletos son errores. No se reserva memoria a partir de una longitud fuera del límite. Los buffers recibidos se borran al liberarse mediante Zeroizing. Solo se escriben respuestas enmarcadas en stdout; no se imprimen diagnósticos ni mensajes fuera del protocolo. Hasta 64 peticiones por proceso; después se cierra. El proceso tiene un presupuesto absoluto de 10 segundos que incluye stdin, stdout y TLS. Al vencer termina con código 1, sin diagnósticos. Esto evita conservar un worker indefinidamente en una tubería atascada. En esa terminación forzada no se garantiza ejecutar todos los destructores de buffers; no equivale a borrado físico de memoria.

Se admite `{ "action": "status", "version": 1 }`. Respuesta: `{ "version": 1, "state": "diagnostic_only", "vault_connected": false }`. Campos desconocidos, otra versión, JSON inválido y órdenes distintas terminan el proceso sin respuesta. No se aceptan rutas, contraseñas, claves maestras ni consultas a la bóveda.

Desde el 20 de noviembre también se admite `{"action":"bridge_status","version":1,"pairing":"JSON del paquete de emparejamiento"}`. El paquete contiene material privado de autenticación TLS y debe manejarse como secreto. El host conecta únicamente a 127.0.0.1, exige TLS 1.3 mutuo y comprueba que el ID del paquete coincide con el ID permitido en su compilación. Envía al par solamente `{"action":"status","version":1}`. Solo acepta versión 1 y las parejas exactas paired_diagnostic/false o paired_bridge/true, con campos conocidos; no reenvía cuerpos arbitrarios. Tras validarla emite su respuesta fija. Las solicitudes deserializadas y los buffers de trama usan borrado al liberar; no se promete borrado físico de todas las copias de bibliotecas, serialización o navegador.

Verificación histórica del diagnóstico: las 3 del host, 5 del canal mTLS y 3 de framing pasaron. Una prueba adicional con ejecutable real, tuberías stdio y socket mTLS pasó mediante compilación sintética para un ID ficticio; después se recompiló sin ID para restablecer denegación por defecto. Comando reproducible: establecer temporalmente EYRAX_EXTENSION_ID=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa y ejecutar `cargo test --locked -p eyrax-desktop-session --test native_host_bridge -- --ignored`, retirando después la variable y recompilando el host. La prueba está omitida por defecto porque requiere esa compilación explícita. No se ejecutó un navegador real ni se generó una conexión de bóveda.

## Identidad y autorización

La compilación normal no permite ningún origen. `EYRAX_EXTENSION_ID` es una variable de compilación opcional: exactamente 32 letras a–p. El argumento de origen del navegador debe ser exactamente `chrome-extension://ID/`, incluida la barra final. La futura instalación debe registrar un manifiesto con `allowed_origins` idéntico, sin comodines; todavía no hay instalador ni registro automático.

El argumento del proceso no demuestra identidad frente a procesos locales que puedan lanzar el ejecutable. No se usa como sustituto de emparejamiento, aprobación de escritorio o autenticación del canal. Antes de habilitar entrega de secretos hacen falta esas capas y una revisión del modelo de amenazas. Un navegador/extensión comprometido sigue dentro del riesgo del cliente autorizado. La página web no debe poder ordenar operaciones arbitrarias al host.

## Pruebas efectivamente ejecutadas · 2026-11-19

```powershell
cargo test --locked -p eyrax-desktop-session --test native_messaging --bin eyrax-native-host
cargo clippy --locked -p eyrax-desktop-session --all-targets -- -D warnings
cargo build --locked -p eyrax-desktop-session --bin eyrax-native-host
```

Cinco pruebas correctas: secuencias de mensajes, Unicode, EOF limpio, truncamiento, longitudes cero/fuera de límite, límite exacto, lecturas fragmentadas/interrumpidas, origen exacto, denegación por defecto, consulta de estado y rechazo de entradas ajenas al contrato. Clippy y compilación correctos. El ejecutable real se lanzó mediante subprocess con origen ficticio sin configurar: salida 1 y stdout/stderr vacíos, tal como se esperaba. El camino permitido fue probado dentro del proceso de pruebas, no mediante navegador real.

No se ejecutó de nuevo toda la suite de bóveda por este módulo independiente; el incremento previo registró 70 pruebas correctas y una integración externa omitida. No se midió cobertura de este incremento. Sigue pendiente el registro y conexión real en Opera y Opera GX, emparejamiento, autenticación, aprobación, bloqueo, revocación y entrega vinculada al documento exacto.

## Recogida implementada · 2026-11-21

fetch_fill admite únicamente version=1, pairing, request_id hexadecimal de 32 caracteres y page con el esquema estricto de PageContext. No acepta confirmed, approval_id, entrada, usuario, contraseña ni ruta. El host transmite solo acción, versión, ticket y contexto al escritorio autenticado.

La respuesta es pending_owner con versión y ticket, o credential con versión, ticket, username y password. Se exige correlación exacta con el ticket pedido, campos conocidos y límites de campos de la bóveda: 1024 bytes UTF-8, sin controles y contraseña no vacía. Estados, versiones, tickets, tipos o campos adicionales se rechazan sin salida. El host deserializa al esquema y vuelve a serializar; no reenvía bytes arbitrarios del par.

Los buffers de entrada/red/salida seleccionados usan Zeroizing y el DTO tipado de credencial usa ZeroizeOnDrop. Esto no garantiza borrar asignaciones parciales de serde en errores, copias de bibliotecas, memoria del SO o cadenas JavaScript. El único stdout permitido contiene la respuesta de mensajería destinada al navegador, no registros.

Pruebas: 6 del host, 3 integraciones explícitas con proceso real/ID sintético y 26 Node. Se verifican espera antes de aprobación, rechazo de confirmed enviado por el navegador, entrega única, limpieza de respuestas JavaScript tardías y salida del host ante stdin inactivo mantenido abierto. La integración JS usa API de navegador adaptada, host EXE y TLS reales. No demuestra instalación en Opera/GX.

Tras cada build sintético se retiró EYRAX_EXTENSION_ID, se recompiló y se comprobó que el host normal deniega el ID ficticio sin salida. El modo compartido identifica su estado como paired_bridge/true; eso no concede una cuenta sin la aprobación local correspondiente.

## Evidencia de Opera GX instalada · 2026-11-21

test_opera_native.py cargó la extensión v0.6.0 habilitada en un perfil nuevo bajo work. El propio navegador confirmó por CDP el user-data-dir de ese perfil. La API real de permisos devolvió activeTab, nativeMessaging y scripting, sin orígenes globales. Esto no acredita un permiso activeTab concedido sobre una página concreta.

Se comprobó primero Host no disponible sin registro, después respuesta nativeMessaging real desde la extensión hacia el EXE preparado para su ID mediante un registro temporal HKCU de EYRAX, y por último Host no disponible tras retirar esa entrada. No se abrió ninguna bóveda ni se envió un paquete privado del canal. Prueba de permisos de sitio, aprobación y autorrelleno reales juntos todavía pendiente; Opera estándar no probado. Registro temporal retirado y ausencia comprobada en HKCU/HKLM y vistas 32/64.
