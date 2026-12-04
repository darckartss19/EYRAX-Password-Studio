# Opera y Opera GX

## Recogida aprobada — código en desarrollo

El host y fetchFillRequest ya pueden recoger una credencial aprobada en el escritorio. Verifican versión, estado, ticket y campos exactos. El host mantiene una duración máxima de proceso de 10 segundos; el campo y la referencia al paquete se limpian al completar, fallar o vencer. La función JavaScript limpia las credenciales recibidas en respuestas inválidas o tardías y entrega al llamador un objeto propio cuya limpieza es su responsabilidad.

La interfaz de extensión todavía no llama a esa función ni rellena el formulario. Los ZIP v0.5.0 anteriores no incluyen estos cambios. Se probaron host EXE y TLS reales mediante API adaptada, únicamente con datos ficticios; no una instalación efectiva de Opera/GX.


## Ventana de revisión v0.5.0 · 2026-11-21

Abrir ventana de revisión crea una ventana de extensión vinculada a la pestaña de origen. Revisa allí el origen y formulario antes de enviar. La URL transporta únicamente los IDs de pestaña y ventana; no transporta paquetes, origen del sitio, documento ni credenciales. La pestaña debe seguir seleccionada en su ventana original; moverla, cerrar, cambiar documento/origen o perder el permiso temporal hace fallar las verificaciones. No se añadieron permisos globales de sitios, almacenamiento, tabs ni background workers.

La ventana puede permanecer abierta al cambiar al escritorio. Sus referencias siguen siendo temporales: la revisión y la solicitud caducan; cerrar pierde el ticket local y no confirma una cancelación. Esta versión aún no aprueba ni entrega contraseñas. La primitiva de entrega exige además que la ventana del sitio tenga foco para contextos de revisión persistente.

El ZIP EYRAX-extension-solicitudes-v0.5.0.zip contiene módulos de producción y este README, sin host EXE ni escritorio. Requiere ambos componentes actualizados desde el repositorio; los ejecutables previamente distribuidos no incorporan esta bandeja. No se ha validado instalación efectiva en Opera/GX. Pruebas: 22 casos Node y renderer Edge con APIs de extensión simuladas; consultar el informe de ventana persistente del repositorio.

## Solicitudes de metadatos · 2026-11-21

El código actual permite revisar origen y formulario y después Enviar solicitud al escritorio. Revalida documento y formulario antes del envío; el escritorio recibe solo metadatos y genera un ticket con caducidad de 30 segundos. Cancelar solicitud enviada usa ese ticket. Cada operación requiere volver a pegar el paquete privado; el campo se vacía antes de contactar al host. Se necesita el host y escritorio actualizados desde este repositorio; los ZIP v0.4.0 anteriores no incluyen este flujo.

La referencia al ticket vive únicamente mientras está abierto el popup. Cerrar no confirma una cancelación: usa la bandeja del escritorio o espera la caducidad. No hay persistencia ni entrega de contraseñas. El popup se cierra normalmente al cambiar a la aplicación de escritorio; usa Abrir ventana de revisión para conservar la vista. El flujo completo de aprobación y entrega sigue pendiente.

Verificación: 18 pruebas Node aprobadas, renderer Edge con API simulada aprobado para envío/cancelación, rechazo de navegación/formulario cambiado y host ausente. El módulo de transporte también se probó contra el host EXE y TLS reales mediante adaptador, sin instalación de Opera/GX. Este apartado resume las pruebas iniciales de solicitudes; el paquete v0.5.0 incorpora además la ventana de revisión descrita arriba. Las secciones siguientes describen versiones anteriores.

## Emparejamiento temporal v0.4.0 · 2026-11-21

El popup muestra su ID y permite pegar el paquete privado del diálogo Emparejar navegador de Tauri. Comprobar puente emparejado envía únicamente bridge_status al host; no envía datos de la página ni solicita credenciales. El campo se limpia antes de llamar a la API, también se limpia en pagehide, y no se usan localStorage/sessionStorage/chrome.storage. No se conserva el paquete para futuras consultas. El mensaje serializado se limita a 16 KiB y se eliminan referencias del objeto de petición al responder, fallar o vencer el plazo de 10 s; no se garantiza borrado físico de cadenas, serialización o GC.

Pasos de prueba: cargar esta carpeta descomprimida como extensión; consultar el ID mostrado; preparar/registrar el host para ese mismo ID; abrir una bóveda ficticia en Tauri; iniciar y mantener abierto su diálogo de emparejamiento; entregar el paquete solamente al campo de esta extensión y comprobar el puente. Al cerrar el diálogo de escritorio se revoca el listener. El host normal sin ID compilado deniega todos los orígenes. El script prepare-host.ps1 prepara archivos, pero no registra el host. La instalación y registro específicos de Opera/GX todavía requieren validación y no se han realizado automáticamente.

Verificación: 15 pruebas Node correctas, popup Edge con API simulada correcto y recorrido del módulo JavaScript con un host EXE y Session/worker mTLS reales correcto mediante adaptador de runtime de pruebas. Este último no demuestra instalación ni permisos efectivos de Opera/GX. Informe: [verificacion-extension-emparejamiento.md](../../docs/verificacion-extension-emparejamiento.md). No se habilitó autocompletado ni entrega de contraseñas. El plazo del popup no garantiza terminar un proceso nativo que siga esperando; revocar desde escritorio sigue siendo la acción que invalida el puente.

| Antes | Después | Motivo |
| --- | --- | --- |
| Solo consulta al host sin par | Formulario explícito para paquete e ID visible | Comprobar el canal emitido por el escritorio |
| Sin entrada de paquete | Campo enmascarado que se vacía al enviar | Limitar la retención accidental del material de autenticación |
| Sin prueba JS/host real | Adaptador de pruebas con EXE, tuberías y mTLS reales | Verificar el protocolo sin afirmar una instalación de navegador inexistente |

## Correcciones v0.3.1 · 2026-11-20

La inspección ya rechaza overrides de destino/método en input type=image, incluso asociado desde fuera del formulario. Usa getters/métodos nativos para que controles llamados getAttribute/elements no oculten las propiedades de form. [Reproducción y pruebas de Codex a partir de G02](../../tasks/gemini/G02-validacion-codex.md). No se añadió una acción de entrega de credenciales al popup.

## Popup v0.3.0 — revisión de formulario

Tras revisar el origen, Revisar formulario de acceso muestra el destino POST de un formulario compatible. No solicita aprobación ni libera credenciales. Se vuelven a comprobar pestaña, ventana y documento antes de inspeccionar. Se borra el destino al revisar de nuevo, fallar la inspección, cambiar el contexto o caducar la revisión. Un mensaje de formulario revisado solo acredita la comprobación de ese momento: antes de entregar habría que revalidarlo de nuevo.

Paquete: `EYRAX-extension-revision-v0.3.0.zip` en outputs de la tarea. Incluye módulos de inspección y entrega, pero no existe una acción de escritura accesible desde el popup. Las APIs de extensión se simularon en `test_popup.py`: revisión correcta, formulario incompatible, reintento, navegación, destino borrado y caducidad con reloj controlado pasaron. También pasaron las 12 pruebas Node y `test_fill.py` con DOM real. No se ejecutó la suite Rust porque este incremento cambia solo extensión y pruebas del renderizador. No se midió cobertura del popup ni se probó la extensión instalada en Opera/GX.

| Antes | Después | Motivo |
| --- | --- | --- |
| Solo mostraba origen | Acción explícita y destino POST revisado | El propietario podrá conocer el destino antes de una futura aprobación |
| Sin estado de revisión del formulario | Espera, error, reintento y limpieza al caducar | Evitar mostrar una revisión anterior como si siguiera vigente |
| Solo pruebas aisladas de inspección | Popup conectado al módulo de inspección | Comprobar el recorrido visible sin conectar secretos |

La [primitiva interna de aprobación](../../contracts/browser-approval-v1.md) ya está implementada y probada en Rust y Session: elección de una entrada, confirmación, uso único, caducidad y descarte al bloquear/suspender. Todavía no hay ruta del popup o del host que la invoque; el canal de aplicación para aprobar y entregar credenciales sigue pendiente. El emparejamiento diagnóstico se describe arriba.

El [módulo interno de entrega al formulario](../../contracts/browser-delivery-v1.md) también está implementado y probado con DOM real de Edge y credenciales ficticias. El popup v0.3.0 ya invoca la inspección y muestra el destino. La escritura por documento exacto sigue sin conectarse al popup/host; los módulos no formaban parte del ZIP diagnóstico v0.2.0.

## Preparar el host diagnóstico para una instalación

Desde el repositorio, con Rust/Cargo y el enlazador Windows configurados, ejecutar `prepare-host.ps1 -ExtensionId ID -Destination RUTA_NUEVA`. Usar el ID que muestra la extensión cargada en ese navegador. El script compila para ese ID, copia el ejecutable y escribe `studio.eyrax.diagnostic.json` con ruta absoluta y un único `allowed_origins`. No modifica el registro. El registro concreto de Opera y GX se validará antes de automatizarlo; no se afirma que el host esté instalado por generar esos archivos.

El script se probó con un ID ficticio, verificando el manifiesto y ejecutando `test_host_process.py` sobre el binario preparado: respuestas de estado correctas, límite de 64 mensajes, rechazo de cabeceras/cuerpos truncados, longitudes inválidas, JSON incorrecto y origen ajeno. Son procesos con tuberías reales; no una conexión desde Opera/GX. El build normal sin `EYRAX_EXTENSION_ID` volvió a compilarse después y sigue denegando todas las extensiones. El timeout de cinco segundos del popup limita la espera de la interfaz, no garantiza terminar un host bloqueado.

| Antes | Después | Motivo |
| --- | --- | --- |
| Popup y host separados | Botón de consulta a `studio.eyrax.diagnostic` | Comprobar disponibilidad sin enviar contexto de la página ni secretos |
| Sin reacción a host ausente | Error textual y reintento; espera limitada a cinco segundos | Evitar un estado de conexión falso o controles bloqueados |

## Prototipo cargable de contexto · 2026-11-19

Ya existe un Manifest V3 con popup y permisos `activeTab`, `scripting` y `nativeMessaging`, sin permisos globales de sitios, almacenamiento ni acceso HTTP propio. En `opera://extensions`, activar modo desarrollador y cargar esta carpeta descomprimida. Repetir por separado en Opera GX con perfil de prueba. La carga real en ambos navegadores todavía está pendiente.

Revisar exige acción explícita y un origen HTTPS sin credenciales incrustadas ni punto final ambiguo en el nombre del servidor. Captura pestaña, ventana, marco principal y `documentId`; vuelve a comprobar el documento exacto. La revisión dura 30 segundos, no se persiste y desaparece al cerrar el popup. Si el navegador no admite identificación o selección por documento, falla sin habilitar una alternativa menos restrictiva. No lee formularios ni rellena campos. El origen revisado no acredita legitimidad del sitio ni autoriza acceso a una bóveda.

Este es un paso de implementación: faltan el enlace del host con operaciones de bóveda, autenticación final de la extensión y aprobación de credenciales desde escritorio, liberación de credencial al documento exacto y revocación. Las comprobaciones JavaScript no sustituyen las futuras autorizaciones del host. El host deberá volver a verificar su propio contexto confiable y nunca confiar únicamente en el origen declarado por la extensión.

Existe ya un [host diagnóstico Rust](../../contracts/native-messaging-v1.md) con transporte limitado y cinco pruebas pasadas. El popup consulta su estado mediante una acción explícita y valida estrictamente la respuesta. No está conectado a la bóveda; la compilación normal deniega todos los IDs. No se ha registrado ningún host en Windows.

Pruebas realizadas:

```powershell
node --test --experimental-test-coverage context.test.mjs native.test.mjs
node --check popup.mjs
python test_popup.py
```

Nueve pruebas Node correctas, cobertura de los módulos `context.mjs` y `native.mjs`: 100% líneas, ramas y funciones. No representa cobertura del popup ni del futuro host. Prueba visual Edge correcta con APIs de extensión simuladas: teclado, revisión, cambio de documento rechazado y reintento. `test_popup.py` requiere Playwright y Edge. También se probaron host ausente y reintento correcto con APIs simuladas. Captura: `popup-host-edge.png`. No se ensayó integración real con Opera, GX, la bóveda o sitios externos.

| Antes | Después | Motivo |
| --- | --- | --- |
| Solo planificación | Popup cargable que explica su alcance | Permite revisar el primer flujo sin entregar secretos |
| Sin estados visuales | Botones de 44 px, foco visible, espera y estado textual | Teclado y errores recuperables |
| Contexto sin vínculo implementado | Documento exacto, marco principal y caducidad | Rechazar navegación o ambigüedad antes de continuar |

Fuentes oficiales consultadas: [activeTab](https://developer.chrome.com/docs/extensions/develop/concepts/activeTab), [scripting y documentIds](https://developer.chrome.com/docs/extensions/reference/api/scripting), [extensiones Opera](https://help.opera.com/en/extensions/). No se añadieron dependencias de producción.

Plan: WebExtensions Manifest V3 y host de mensajería nativa con IDs permitidos. Verificar instalación, permisos y registro del host por separado en Opera y Opera GX. [Documentación de Opera](https://help.opera.com/en/extensions/message-passing/)

Solicitar permisos mínimos. Exigir acción del usuario. Vincular autorización a origen HTTPS exacto, pestaña, marco y documento. Revalidar antes de liberar el dato y denegar marcos de distinto origen y documentos reemplazados. Probar bloqueo, navegación y revocación con datos ficticios. Verificar passkeys separadamente de autofill. Después, validar Chrome, Edge, Firefox y Brave.
