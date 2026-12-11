# Línea base e integración — 2026-12-11

## Alcance comprobado en esta sesión
Avance parcial de T01 y comprobación de solo lectura de T29. No cierra la beta ni el ciclo A → B → desinstalación. Se conserva el mismo directorio de trabajo. Claude confirmó lectura y mantiene T13.lock; sus cambios Android activos se excluyen de esta publicación.

## Comparación previa a publicar

| Origen | Referencia observada | Archivos fuente (blobs) |
|---|---|---:|
| GitLab privado | codex/beta-sync-2026-12-06-ezbyx @ 5c504f26ef8d7c180ab1b1c5858928ac73997ab4 | 289 |
| GitHub público | main @ ac3594944ac46b2a92b7cdb829fbf28ea0e6933f | 189 |

Se comparó SHA-1 del objeto Git sobre bytes crudos (cabecera blob y contenido), sin filtros CRLF. GitHub estaba atrasado respecto de la rama privada; no equivale a la fuente local actual. LICENSE y la licencia de Gradle existen remotamente y faltan localmente: se conservan al publicar, sin eliminar archivos remotos.

La carpeta local carece de commits propios: git status presenta los archivos como no rastreados. Por eso la publicación usa acciones explícitas vía conectores, conservando los archivos remotos fuera de la selección. No se modifica índice ni rama compartida. No debe usarse git add . para resolver esta situación.

## Ensayo de instalador: observación nueva
- El ejecutable instalado de ensayo sigue en 0.1.1-test.1; no se instaló B.
- La bóveda ficticia conserva SHA-256 E321018549A3B468997283916876A67D8DC54397938181265E468D2A882441B9.
- El probe de solo lectura reabrió la bóveda: syntheticOnly=true, readable=true, revision=0, entries=1.
- Pasaron nuevamente los cinco casos del verificador NSIS: marcador esperado, ausencia, duplicado, referencia ya tipada y otro byte alterado. Esta ejecución no cambia instalador ni bóveda.
- No se ejecutó actualización ni desinstalación y no se cerró ninguna ventana. La observación histórica de accesos directos sigue sin causa atribuida.

## Selección para publicación
Documentos del plan conjunto, objetivo de Claude, reglas y esta línea base. GitHub recibe además la línea base ya verificada de áreas Codex que GitLab ya contenía: actualizador opcional, lector QR de escritorio, distribución e informes. Los archivos activos de Android y el registro mutable de Claude quedan fuera hasta su entrega. Las instrucciones CLAUDE.md sí se publican.

Cambios locales anteriores del ensayo NSIS (builder, helper, probe y sus pruebas) siguen pendientes de un cambio atómico con la mejora del runner de pruebas; no se mezclan con esta integración. El builder publicado debe conservar la revisión previa de GitLab, que no depende del helper local aún no publicado.

No se generan paquetes de aplicación ni un mapa nuevo: esta sesión documenta e integra fuente ya existente. El mapa del 11 de diciembre v1 y sus límites siguen vigentes. No hay firma de producción ni actualizaciones automáticas activadas en los binarios entregados.

## Pendientes
T01: completar matriz versión/fuente/paquete y cerrar diferencias históricas; T02: decisiones de frontend/persistencia; T29–T32: ciclo instalado y canal privado real; tareas Claude: consultar registro local y bloqueos. La revisión global espera la orden del usuario. Cada autor sigue probando sus cambios.