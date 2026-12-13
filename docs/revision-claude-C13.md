# C13: revisión de las entregas de Claude del 13 de diciembre

Fecha: 2026-12-13. Codex. Se leyó la sesión real EYRAX Password Studio de Claude Code y se cotejaron los archivos compartidos. No es revisión global ni aceptación de beta.

## Resultados contrastados

| Entrega | Comprobación de Codex | Alcance aceptado |
|---|---|---|
| CL04, respaldo PostgreSQL | Nueva ejecución de `backup.test.mjs`, salida 0 | Dos instancias aisladas, datos/permisos/restricciones restaurados y cierre de dispositivos/copias. También reproduce la divergencia descrita abajo. No pasa por clientes ni HTTP. |
| CL05/CL07, límite y conexión perdida | Nueva compilación bloqueada, 0 avisos/errores; **7 bloques PASS en cada modo**, multiusuario y privado, runtime 10.0.16 | Límite por sub autenticado; interrupción de escritura no aplica cambios y reintento aplica una vez; base inaccesible devuelve 500 opaco. No despliegue real. |
| CL06, extensión | **30 pruebas Node**, 0 fallos; nueva ejecución de `test_fill.py` y `test_popup.py` tanto en Edge como Chrome | DOM real y popup con API del navegador simulada. Sin instalación ni host nativo real en Chrome. |
| CL03-d, muerte de proceso | Inspección de controlador y dos registros finales del mismo APK `4508857f…76f9` | Proceso distinto en misma tarea, bóveda bloqueada, reapertura y revisión no guardada descartada. Ejecución de Claude; Codex no repitió el ensayo Android. La afirmación de búsqueda en disco queda pendiente de R3. |

Los registros independientes están en `work/C13-backup-independent.log`, `C13-api-build.log`, `C13-api-multi.log`, `C13-api-private.log`, `C13-extension-node.log` y `work/C13-extension/`. Los dos modos API finalizaron sin errores. Se compiló con el SDK existente de `work/dotnet`, pero se ejecutó la aplicación exclusivamente con el host/runtime parcheado `work/dotnet-10.0.16`; ese directorio de runtime no contiene SDK. No se descargó uno nuevo ni se presenta el SDK anterior como parcheado.

La revisión del middleware confirma autenticación y autorización antes de UseRateLimiter y la partición por sub. El límite sigue en memoria por proceso y no cuenta peticiones sin autenticar; no equivale a una protección de entrada distribuida.

## Hallazgo pendiente: historial tras restauración antigua

Reproducido independientemente en SQL: el dispositivo A confirma revisión 3; el servicio restaura revisión 2; otro dispositivo publica una revisión 3 distinta; consultar desde 3 devuelve empty. La revisión numérica no distingue esos historiales. Revocar dispositivos/copias antes de reabrir limita el acceso, pero no corrige este defecto de protocolo.

Queda para Codex en contrato y núcleo: anclar el checkpoint/cursor a una operación o historial y rechazar coincidencias numéricas de otro historial, con pruebas de cliente y servidor y política de compatibilidad. No se cambia aquí el contrato ni se acepta la sincronización tras restauración como cerrada.

## R3: el escaneo Android puede aceptar errores como ausencia

`seed_on_disk()` llama a `shell(..., check=False)`; `adb()` devuelve únicamente stdout. Un error de grep o run-as puede devolver stdout vacío y contarse como ausencia. Esto no demuestra que tal error ocurriera en los dos emuladores; sí limita lo que prueban esas aserciones. Se conserva la evidencia funcional de muerte/reapertura, sin certificar ausencia de secretos en disco a partir de ese controlador.

Se envió la devolución en la sesión real de Claude y se observó el mensaje enviado y su respuesta en curso. Corrección solicitada: distinguir código 1 sin coincidencias de errores, conservar stderr y fallar cerrado, añadir controles positivo/negativo/error y verificar la búsqueda real en API 26/36. No se afirma que la corrección esté hecha o recibida en disco hasta comprobarlo. No se editaron sus archivos mientras toma T13.

## Captura sobrescrita

Original declarado por Claude: `08cb907be7095c5cb15fc03b4eb57ffb61c54173d8a93b16047abba366d5bd04`. El PNG no figura en los árboles actuales main ni ramas de integración de GitLab/GitHub revisados; no se recuperó de esos repositorios. No se agotaron todos los posibles respaldos históricos.

La captura actual `E57D223F6FEC239EDCD10A4C37158588B72D58F34408A7CCE3AD3952ED5488B7` se conservó, sin sustitución, como `work/C13-extension/claude-edge-snapshot-2026-12-13.png`. Las nuevas pruebas usaron EYRAX_SHOTS dentro de work y no volvieron a escribir las capturas de evidencia del repositorio. No se publica ese PNG bajo la identidad del original perdido.

## Pendientes y presupuesto

La recepción gráfica QR/PNG por bytes del puente móvil es otra solicitud a Codex, aún pendiente. T10 conserva los negativos/cancelaciones/exportación nativos; no se descartan por revisar estas entregas. Teléfono físico, identidad externa y navegadores instalados mantienen sus criterios originales. No se compraron herramientas, activaron APIs de pago ni ampliaron cuotas. La revisión no fusiona ramas ni publica paquetes de producción.

Mapa v10: 2701 nodos, 5927 aristas y 130 comunidades, [cinco archivos en Drive privado](https://drive.google.com/drive/folders/1eb7HPuhNY40SRr0FWtBXvRtuLETMRU3X) cotejados por SHA-256, tamaño y permisos. Incluye el directorio compartido y puede reflejar Android R3 en curso; no acredita aceptación de ese trabajo. La publicación de C13 excluye los archivos Android y el registro de Claude mientras mantenga su bloqueo.
