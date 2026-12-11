# Publicación de invitaciones desde Tauri — 21 de noviembre de 2026

## Comportamiento entregado

Desde Abrir copia compartida → Usar invitación remota → Publicar copia cifrada, el propietario indica servidor HTTPS, token, ID de invitación, bóveda remota, destinatario, vencimiento y código. La aplicación propone un UUID nuevo y una hora de vigencia; el usuario confirma que conserva archivo, código e ID. Después se abre el selector nativo para elegir una copia `.eyrax-share` exportada anteriormente.

El puente autentica una única lectura del archivo con su código y envía exactamente esos bytes cifrados. No genera otra clave ni altera el archivo. El código y la contraseña no forman parte de la petición HTTP. La confirmación, UUID y fecha RFC3339 se validan antes de publicar; el plazo admitido es futuro y de hasta siete días según el reloj local. La API conserva la autoridad sobre propietario, destinatario y vencimiento según su propio reloj.

Cancelar o fallar mantiene los metadatos del formulario y limpia token/código. No hay reintento automático. Un 409 sigue siendo error, no acredita que la publicación anterior corresponda a esos datos. Un fallo de red puede ocurrir después de la aceptación del servidor: conservar archivo, código e ID permite investigar o revocar sin crear otra clave. El usuario debe conservar esos tres elementos antes de autorizar; no se genera un diario persistente con sus metadatos.

## Pruebas realizadas

- Prueba inicial por API ausente: `work/share-publication-red.log`.
- Bóveda: **2 pruebas pasadas**, `work/publication-vault-tests.log`, con autenticación de bytes exactos, código incorrecto y manipulación.
- Puente: **16 pruebas pasadas**, `work/publication-session-tests.log`. Incluye validación sin red, confirmación, fecha inválida/pasada/fuera de plazo y un servidor TLS local que comprueba PUT, sobre exacto y ausencia de código/contraseña en el cuerpo. Acepta 201, rechaza 409 y conserva el archivo. El mismo escenario verifica lectura y revocación con 403/404.
- Tauri MockRuntime: **19 pruebas pasadas**, `work/publication-tauri-final-tests.log`. Comprueba origen remoto, campos extra, confirmación y vencimiento rechazados antes del selector. El nombre interno del enum se cambió a `DesktopAction` sin modificar acciones serializadas y se redujo el tamaño de `Reply` mediante Box; las regresiones de aprobación del navegador pasaron.
- Interfaz Edge con IPC simulado: PASS, `work/publication-renderer.log`, incluyendo confirmación, vencimiento, cancelación del selector simulada, error/success, ID conservado, limpieza y respuesta tardía tras cerrar tanto lectura como publicación.
- Suite gráfica previa: PASS, `work/renderer-after-publication.log`.
- Aplicación real/WebView2 y puente real: PASS, `work/publication-native.log`. Perfil nuevo dentro de `work`, sin bóveda ni credenciales reales. Se comprobaron arranque, acciones inválidas, publicación/revocación sin confirmar, código de lectura inválido, permisos de shell denegados, almacenamiento del navegador vacío y apertura del formulario. Imagen: `work/publication-native.png`. Se cerró la instancia lanzada para esta prueba.
- Clippy con `-D warnings`: PASS en workspace completo (todos los targets/features) y Tauri (todos los targets). Registros: `work/publication-root-clippy.log`, `work/publication-tauri-clippy.log`.
- Compilación real: PASS, `work/publication-tauri-build.log`; persiste la advertencia GNU conocida de combinación de manifiestos `.rsrc`.
- Graphify local sin proveedor externo: 1566 nodos, 3150 relaciones, 86 comunidades.

Las rutas `work/` son relativas a la carpeta principal de trabajo. Se reutilizó `time` 0.3.55, ya presente en las dependencias, para validar fechas; se actualizaron los dos Cargo.lock sin descargar una biblioteca nueva ni cambiar el cifrado.

## Entregable y límites

ZIP: `outputs/EYRAX-tauri-publicacion-gnu-windows-x64.zip`, relativo a la carpeta principal. Contiene EXE, WebView2Loader.dll, README y LEEME-PRUEBA.txt; las cuatro entradas se comprobaron contra sus fuentes. SHA256: `97A7F0EBF5DE54BF038579CB4C04F9207DF0D2AFA23574D453C443BF0B1023BF`.

Requiere Windows x64 y WebView2 Runtime. No es un instalador firmado. La prueba nativa no abrió el selector ni publicó contra la API ASP.NET/PostgreSQL. Ese recorrido combinado, pérdida de respuesta con servidor real y uso entre equipos siguen pendientes, junto con los requisitos generales de la beta. La función conserva una copia ya exportada; una actualización posterior de la entrada no modifica lo que se compartió. Solo datos ficticios, sin garantía de borrado físico de copias JavaScript/TLS/SO. No es una beta completa.
