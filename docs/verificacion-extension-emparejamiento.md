# Extensión v0.4.0 · Emparejamiento diagnóstico temporal

Verificación completada el 21 de noviembre de 2026. Datos y credenciales de prueba ficticios. No es una beta completa ni una auditoría externa.

## Cambio

El popup muestra el ID de extensión y ofrece un campo enmascarado para el paquete generado por Tauri. Al enviar, borra el campo y llama a pairedDiagnosticStatus, que valida el tamaño UTF-8 del mensaje completo antes de enviarlo al host fijo studio.eyrax.diagnostic. Solo se acepta una respuesta cerrada con version=1, state=paired_diagnostic, vault_connected=false. No se transmiten contexto de página ni peticiones de contraseñas.

El paquete no se persiste. El objeto de petición pierde su referencia al paquete al completar, fallar o vencer el plazo. pagehide borra el campo. Las cadenas JavaScript son inmutables y el transporte las serializa: estas medidas no garantizan borrado físico. Tras timeout pueden quedar operaciones del proceso nativo en curso; el popup no afirma revocar el servidor de escritorio.

## Evidencia

| Comprobación | Resultado |
| --- | --- |
| Node: contexto, entrega y consultas nativas | 15 pruebas correctas |
| native.mjs bajo cobertura de Node | 100% de líneas, ramas y funciones |
| Cobertura agregada de los módulos cargados por Node | 66.83% de líneas; forms.mjs se ejecuta en pruebas DOM separadas y esa ejecución no está agregada a esta medición |
| Popup en Edge con API simulada | Correcto: campo vacío antes de llamar a la API, respuesta correcta/error, reintento, limpieza en pagehide, ID visible y almacenes locales vacíos |
| Integración explícita Rust/Node/host/TLS | Correcta con ID sintético y paquete emitido por Session cifrada ficticia; el módulo JS usa un adaptador de runtime que lanza el EXE real y verifica su respuesta por stdin/stdout |
| Host normal después de retirar ID sintético | Compilado y comprobado: rechaza el origen ficticio sin emitir datos |
| Clippy workspace | Correcto con todos los targets/features y -D warnings |

La prueba con adaptador ejecuta pairedDiagnosticStatus de producción y el worker real de Session sobre mTLS. La API runtime.sendNativeMessage se sustituye por el adaptador: no demuestra registro del host, carga de extensión o permisos reales del navegador. La prueba gráfica también simula esas APIs. No se ha validado instalación en Opera ni Opera GX. No se repitió toda la suite Rust o DOM de formularios por este incremento; la lógica de rellenado no cambió.

## Reproducción

Desde extensions/browser:

```powershell
node --test --experimental-test-coverage context.test.mjs native.test.mjs delivery.test.mjs
node --check popup.mjs
python test_popup.py
```

La integración de proceso está en crates/desktop-session/tests/native_host_bridge.rs. Requiere ejecutar explícitamente la prueba omitida con EYRAX_EXTENSION_ID=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa y recompilar después sin esa variable; los comandos completos figuran en contracts/native-messaging-v1.md. El adaptador Node es test_host_adapter.mjs, no se incluye en el ZIP de la extensión. Los tests Python requieren Playwright y Edge.

## Pendiente

Entregable: EYRAX-extension-emparejamiento-v0.4.0.zip en outputs de la tarea. SHA256: `0E4F89EE76F94D3166DC5EDECDA6BC50ECB1FA9A26B854B13085C1AA5526E1B7`. Contiene solo los módulos de producción, manifest y README; el adaptador de subprocess es exclusivamente de pruebas y queda fuera del ZIP.

Registro/instalación reales en Opera/GX, recorrido de ambos productos con perfiles de prueba, protocolo de solicitudes de credenciales con correlación y aprobación del propietario en escritorio y entrega al documento autorizado. Todavía no se entrega ninguna contraseña desde el popup. La importación del paquete aquí sirve solo para la consulta diagnóstica y no crea una relación persistente entre dispositivos.
