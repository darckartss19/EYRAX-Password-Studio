# Opera GX: extensión instalada y mensajería nativa real

Fecha: 2026-11-21. Solo datos de prueba; no se abrió ninguna bóveda ni se transmitieron credenciales.

## Evidencia observada

Se localizó Opera GX en C:/Users/darckpc/AppData/Local/Programs/Opera GX/opera.exe (versión de archivo 139.0.6053.63). El navegador de la prueba informó Chrome/155.0.8059.85 por CDP. Se cargó el código de extensión v0.6.0, habilitado, con ID naenjnkgbhfadbbgflfmppjojmghmaic, y la ventana mostró el mismo chrome.runtime.id real.

Se creó un perfil nuevo, exclusivo de esta prueba, en work/opera-native-f74901e4-bd30-4ce4-8a0b-21bfe2c9c173. Browser.getBrowserCommandLine confirmó exactamente ese user-data-dir. No se reutilizó el perfil habitual. Se añadió --enable-automation a la ejecución de prueba para poder verificar esa propiedad; el primer intento de introspección sin ese argumento fue rechazado por Opera, antes de modificar el registro.

chrome.permissions.getAll real devolvió activeTab, nativeMessaging y scripting, con origins vacío. Esto prueba permisos declarados, no una concesión activeTab sobre un sitio concreto ni ejecución real de scripting sobre ese sitio.

## Prueba de conexión

1. Se verificó ausencia del nombre studio.eyrax.diagnostic en HKCU/HKLM y vistas 32/64. Sin registro, el botón de la extensión mostró Host no disponible.
2. Se preparó el host desde el monorepo para el ID real. SHA256 del EXE preparado: 728602FD76DAB8F2E4DCAF8A0E14B332AFA46FF1E43F9ABC4D7EDEFA8061A721. La prueba exige ese hash independiente y verifica el manifiesto, origen exacto y respuesta del EXE antes de registrarlo.
3. Se creó temporalmente solo la entrada HKCU de EYRAX, sin sobrescribir registros existentes. Opera GX encontró el host mediante el registro de Chrome. El botón real mostró Host diagnóstico conectado. Una llamada adicional a chrome.runtime.sendNativeMessage real devolvió version=1, state=diagnostic_only, vault_connected=false, sin runtime.lastError.
4. Se retiró la entrada temporal. El botón volvió a mostrar Host no disponible. Se comprobó nuevamente ausencia en HKCU/HKLM, vistas 32/64.

No se sustituyeron chrome.runtime, chrome.permissions ni otras APIs del navegador. Esta prueba comprueba transporte nativo instalado, no el recorrido completo de autorización y autorrelleno sobre un sitio.

Código reproducible: extensions/browser/test_opera_native.py. Exige Opera, manifiesto, ID esperado, SHA256 esperado y work-dir explícitos. Registro: work/opera-native-test.log. Recibo: work/opera-native-f74901e4-bd30-4ce4-8a0b-21bfe2c9c173/native-host-test-receipt.json, estado removed. Captura: work/opera-native-f74901e4-bd30-4ce4-8a0b-21bfe2c9c173/opera-native-connected.png.

## Seguridad de la prueba

Cuatro pruebas unitarias aprobadas con registro simulado, en test_opera_native_safety.py: hash distinto impide ejecutar el binario; registro previo no se sobrescribe; fallo al escribir el valor limpia la clave vacía asignada; modificación de otro propietario se conserva en vez de borrarse. El caso de escritura parcial falló antes de corregir el orden de seguimiento y pasó después. Registros work/opera-native-safety-red.log y work/opera-native-safety-green.log. No se modificó el registro real durante esas unitarias.

La limpieza elimina únicamente la clave de host creada y solo si sigue vacía o contiene exactamente su manifiesto, sin otros valores/subclaves. No borra carpetas, binarios ni claves ajenas. El recibo identifica cambios externos y conserva esos registros. Las vistas HKCU compartieron la clave física en este equipo; el recibo registró la vista creada. No se modificó HKLM.

Después de compilar el host específico se reconstruyó el binario normal sin ID explícito, que conserva denegación por defecto. No se instaló el host permanentemente. Los perfiles aislados y archivos de prueba permanecen bajo work para revisión.

Fuentes consultadas: https://help.opera.com/en/extensions/message-passing/ y https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging . Opera documenta el registro Chrome/HKLM; el funcionamiento HKCU en esta versión se comprobó empíricamente, sin afirmar compatibilidad universal.

## Pendiente

Permiso efectivo sobre página mediante invocación de la extensión, aprobación y relleno reales juntos en Opera GX; prueba de foco entre ventanas reales; Opera estándar; instalación permanente con consentimiento y reversión, y restantes fases de la beta. No se regeneraron ZIP: el código de producto v0.6.0 no cambia por esta verificación. No es una beta completa ni apta para credenciales reales.

Graphify actualizado localmente, sin backend LLM: 1534 nodos, 3055 relaciones, 73 comunidades. No se midió cobertura agregada. Rutas work relativas a la carpeta de la tarea, dos niveles por encima de outputs/EYRAX.
