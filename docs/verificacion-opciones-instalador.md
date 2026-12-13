# Opciones de instalación y accesos directos — C05, 2026-12-11

## Pregunta investigada
La primera sesión A dejó accesos directos y posteriormente apareció una instancia de la aplicación, pese a que el controlador había solicitado /NS y no /R. Esa observación histórica no prueba qué proceso creó cada elemento. Se contrastó el comportamiento actual con el mismo instalador B en dos instalaciones controladas, sin modificar su código.

Guía utilizada: systematic-debugging, comparación de una variable por caso. La implementación NSIS de shortcuts.nsh omite accesos nuevos cuando NoShortcutMode=1 o UpdateMode=1, salvo migraciones WiX; la función de éxito solo solicita abrir la app si recibe /R. Estos casos no migran WiX y no usan /R.

## Prueba realizada
Paquete B 0.1.1-test.2 ya verificado, SHA-256 AF53626AA0FE8DA5FCF96777D75B60F4070E8F38E53496E21AF7582A04E27A96. Identidad exclusiva EYRAX Password Studio Pruebas, directorios nuevos bajo work, registro de desinstalación y accesos directos ausentes antes de cada caso. Se guardaron previamente las preferencias de esa identidad, que apuntaban a la sesión ficticia anterior.

| Caso | Resultado de instalar | Accesos directos | Procesos de app al comprobar | Desinstalación |
|---|---|---:|---:|---|
| /S /NS /D=destino | Salida 0; registro y carga útil B correctos | 0 | 0 | Ejecutable/desinstalador, inscripción y accesos ausentes. |
| /S /D=destino | Salida 0; mismo paquete y carga útil | 2, escritorio y menú Inicio, ambos apuntan al destino de ese caso | 0 | Ejecutable/desinstalador, inscripción y accesos ausentes. |

El único parámetro funcional diferente fue /NS; cada instalación tuvo un directorio nuevo para aislar el caso. La prueba conserva un origen de preferencias del ensayo previo, no es una máquina o perfil de Windows nuevo. No se usaron UI, /R, cierre forzado ni borrado recursivo manual. Las operaciones del instalador/desinstalador se limitaron a la identidad de prueba tras validar su propiedad.

## Comprobación final
Las preferencias originales se restauraron y se cotejaron por nombre, tipo y valor. No hay registro de desinstalación HKCU del ensayo, accesos directos ni procesos desde los destinos nuevos. La bóveda ficticia original y su respaldo conservan SHA-256 E321018549A3B468997283916876A67D8DC54397938181265E468D2A882441B9 y ambas se reabrieron con revision=0 y una entrada ficticia.

## Conclusión y límites
El problema de creación de accesos con /NS no se reprodujo en estos casos con B. El control sin /NS sí creó los dos enlaces esperados, por lo que la ausencia con /NS no se debe a un mecanismo de detección que nunca encuentre accesos. No se cambió el instalador por una hipótesis no demostrada.

La causa exacta de la observación inicial A sigue sin atribuirse. La inspección sin procesos al finalizar no es una traza de todos los procesos durante cada milisegundo de instalación. T30 conserva pendiente el cierre de revisión sobre esa observación; estos resultados reducen la incertidumbre, no inventan una causa ni sustituyen la aprobación global solicitada por el usuario.

## Archivos efectivamente conservados
En work de la sesión: lifecycle-shortcut-controls-2026-12-11.ps1, shortcut-controls-2026-12-11.log y shortcut-controls-result-2026-12-11.json. Los directorios por caso contienen owner.json, el respaldo de preferencias y state.json. No repetir el controlador sobre una instalación existente: sus comprobaciones abortan para evitar modificar una identidad ajena.

No cambió código de producto ni relaciones de código del proyecto, por lo que sigue vigente el mapa v5 publicado y verificado en la tarea anterior. No se generaron claves, compras, paquetes nuevos o actualizaciones de producción.