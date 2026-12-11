# Copias compartidas de solo lectura en Tauri

Paquete: `EYRAX-tauri-comparticion-gnu-windows-x64.zip`.
SHA-256: `B378E5E3DAA743E9D9EB76BC7FFCC76456CF0045CFA0CF25513819AAF37E37A5`.

## Implementación

Exporta una sola entrada como archivo cifrado independiente `.eyrax-share`. Su contenido está limitado a título, usuario, URL y contraseña vigente. Excluye TOTP, historial y otras entradas. Se reutilizan el formato y las operaciones criptográficas del motor. La codificación hexadecimal usa data-encoding, paquete ya presente en el proyecto, ahora declarado también en el puente; no se agregó un algoritmo criptográfico.

El código de 64 caracteres hexadecimales es independiente de la frase maestra. Se muestra oculto, permite revelarlo y se limpia al cerrar; no se guarda en la bóveda. Un destino existente no se sobrescribe. Exportar conserva revisión y cambios pendientes.

Abrir una copia compartida no adopta una bóveda ni cambia la sesión. El resultado tiene un tipo separado de cuatro campos y una vista marcada Solo lectura, sin controles de edición. Puede leerse con la bóveda bloqueada. El archivo no tiene caducidad ni revocación automática; el destinatario puede conservar lo que haya leído. Las invitaciones temporales de la API son otro flujo, pendiente en Tauri.

| Antes | Después | Motivo |
| --- | --- | --- |
| Sin copia compartida en Tauri | Selección de una entrada y alcance explícito | Identificar qué se entrega |
| Sin código independiente visible | Campo oculto, Mostrar y aviso de conservarlo por separado | No confundirlo con la frase maestra |
| Archivo confundible con bóveda | Tipo y vista de lectura separados | Evitar adoptar o editar la bóveda original |

## Pruebas realizadas

- La prueba del puente se escribió primero; falló por ausencia de la API.
- Una prueba del puente pasó con archivos cifrados reales: exportación de una entrada con historial y TOTP, lectura con código en minúsculas, contraseña vigente correcta, payload limitado a cuatro campos, exclusión de otros secretos, revisión/estado conservados, rechazo de sobrescritura, código inválido/incorrecto y archivo alterado.
- La misma prueba comprueba que una copia válida no puede abrirse como bóveda usando el código binario correcto; leerla deja al destinatario bloqueado y sus operaciones de alta son rechazadas. Exportar con sesión bloqueada también se rechaza.
- Siete pruebas del paquete Tauri pasaron mediante MockRuntime y handler real. La nueva comprueba rechazo de rutas suministradas por el frontend y exportación bloqueada antes de abrir un selector. Se mantienen las pruebas de permisos y de los comandos anteriores.
- Clippy del workspace con todos los objetivos/funciones y del paquete Tauri con todos los objetivos, advertencias como errores: código 0. Formato Rust y sintaxis JavaScript comprobados. Cargo.lock del workspace y del cliente nativo actualizados para la dependencia directa ya existente.
- Renderizador Edge con IPC simulado: pasado para exportación cancelada y creada, máscara/revelación/limpieza del código, estado del propietario conservado, código erróneo, vista compartida desde sesión bloqueada, texto HTML inerte, máscara de contraseña, ausencia de controles de edición y limpieza al cerrar. También pasaron los recorridos anteriores del renderizador.
- Captura renderer-comparticion-edge.png inspeccionada visualmente; representa IPC simulado.
- Compilación GNU: código 0; continúa la advertencia `.rsrc merge failure: multiple non-default manifests`. MSVC y revisión de dependencias gráficas siguen pendientes.
- ZIP extraído en una carpeta nueva: proceso vivo y ventana «EYRAX Password Studio · Pruebas» tras tres segundos; cierre normal solicitado. Incluye WebView2Loader.dll junto al ejecutable. Demuestra arranque, no el recorrido completo de compartición en WebView2.
- Graphify local sin LLM: 1015 nodos y 1916 relaciones. SQL sigue sin símbolos por falta de tree_sitter_sql.

## Límites

Las pruebas de handler usan MockRuntime y las de Edge simulan IPC. Queda pendiente el recorrido completo de exportar/abrir con selectores nativos y dispositivos físicos. No se midió cobertura global, no se repitieron la API/PostgreSQL ni todas las pruebas del motor. El cliente Tauri sigue necesitando sincronización, importación e invitaciones temporales. El resto del alcance continúa en estado-beta.md. No se garantiza borrado de copias administradas de texto dentro de WebView/JavaScript. Usar datos ficticios.
