# EYRAX — Lista de trabajo del plan 2026-12-11

Responsables: Codex y Claude según [reparto vigente](plan-conjunto.md). Referencia de alcance, dependencias y comprobaciones: [plan completo](plan.md). Las casillas indican cierre de aceptación, no mera existencia de código. Las tareas pendientes conservan sus condiciones de cierre; las verificadas se identifican con evidencia y alcance.

| ID | Fase | Tarea y condición de cierre | Comprobación |
|---|---|---|---|
| T01 | F0 | Conciliación C08 comprobada; matriz completa y procedencia reproducible de todos los paquetes pendientes. | [Versiones iguales con APK distintos y hashes cotejados](../docs/verificacion-linea-base-C08.md). |
| T02 | F0 | Decisión para beta local documentada en C09; migración y persistencia definitiva siguen en T06. | [ADR 0006: frontend actual, instantáneas y compatibilidad](../docs/adr/0006-frontend-y-persistencia-beta.md). |
| T03 | F1 | Revisar formato, claves, límites y compatibilidad exactos. | Pruebas negativas y vectores del núcleo. |
| T04 | F1 | Relectura C06 y terminación del escritor C07 verificadas; otras etapas, cortes físicos y revisión independiente pendientes. | [C06](../docs/verificacion-escritura-verificada.md) y [dos terminaciones reales de proceso](../docs/verificacion-terminacion-escritor.md). |
| T05 | F2 | Cerrar CRUD, organización y búsqueda con ventanas reales. | Recorrido WebView2 y persistencia/reapertura. |
| T06 | F2 | Completar persistencia definitiva y varias bóvedas sin mezclar datos. | Migración, reversibilidad y aislamiento de sesiones. |
| T07 | F2 | Verificar bloqueo, suspensión, cierre y recuperación de cambios. | Reloj real, pausa del sistema y fallos de proceso. |
| T08 | F3 | Completar políticas, lotes y modo memorable del generador. | Reglas y límites; entropía sin contar referencias personales. |
| T09 | F3 | Cerrar propuestas/confirmación/guardado en escritorio y móvil. | Cancelación, obsolescencia, reanudación y aprobación nativa. |
| T10 | F4 | C12: restauración positiva y reapertura verificadas en Tauri con selectores reales; exportación, cancelaciones y negativos nativos pendientes. | [C12 nativo](../docs/verificacion-recuperacion-nativa-C12.md); [C11 renderer/motor](../docs/verificacion-formulario-recuperacion-C11.md). |
| T11 | F4 | Validar USB real y restauración en otro equipo. | Retirada de unidad, dos copias y pérdida del equipo original. |
| T12 | F5 | APK experimental CL03-c incorpora núcleo posterior a C06; nueva versión de distribución inequívoca pendiente. | [Hashes, firma debug y ABI cotejados](../docs/revision-android-CL03c-codex.md); teléfono físico en T14. |
| T13 | F5 | URI y recreación/rotación/Home: 8/8 en API 26 y 36 en CL03-c; muerte real de proceso, QR/documentos restantes pendientes. | [Revisión y límites del ajuste de foco](../docs/revision-android-CL03c-codex.md). |
| T14 | F5 | Homologar en teléfono ARM64 físico y actualización de APK. | Instalación, pausa, reinicio, restauración y firma estable. |
| T15 | F6 | Integrar identidad real y autorización/entrega de claves por dispositivo. | OIDC/HTTPS real, alta y revocación verificadas. |
| T16 | F6 | Cerrar sincronización/conflictos reales y detectar historiales divergentes tras restauración antigua. | Dos equipos, offline y reintento; [C13: defecto de checkpoint reproducido en SQL](../docs/revision-claude-C13.md). |
| T17 | F6 | CL04/05/07 verificadas por Codex: respaldo, límite por identidad y corte de escritura; operación completa pendiente. | [C13](../docs/revision-claude-C13.md): 7 bloques por modo; migraciones con datos y protocolo tras restauración pendientes. |
| T18 | F7 | Cerrar concesión de lectura por elemento y destinatario. | Acceso cruzado y ausencia de escritura. |
| T19 | F7 | Verificar revocación/vencimiento en recorrido remoto completo. | Propietario/API/invitado con equipos distintos. |
| T20 | F8 | Completar auditoría local y catálogo con cancelación/rendimiento. | Catálogo grande, privacidad y ausencia de mutaciones. |
| T21 | F8 | Homologar TOTP con proveedores/dispositivos de prueba. | Vectores, reloj, algoritmos y persistencia. |
| T22 | F8 | Cerrar PNG/URI y captura QR autorizada, si se incorpora. | Casos ambiguos/malformados y aprobación tras editar/cancelar. |
| T23 | F9 | Implementar passkeys de acceso a EYRAX. | Origen, desafío, presencia, recuperación y revocación. |
| T24 | F9 | Definir e implementar capacidades reales de passkeys externas. | Matriz de plataformas y pruebas por capacidad declarada. |
| T25 | F10 | Completar Opera estándar y Opera GX con conector instalado. | Emparejamiento, origen, navegación y bloqueo/revocación. |
| T26 | F10 | DOM/popup Edge y Chrome verificados en C13; homologación de extensión instalada pendiente. | [C13](../docs/revision-claude-C13.md); sin host/permisos reales en Chrome. |
| T27 | F11 | Completar importación/exportación por proveedor sin dependencia externa. | Formatos, duplicados, límites, error y reversibilidad. |
| T28 | F11 | Cerrar conectores adicionales solo con alcance/permisos definidos. | Desconexión preserva bóveda; sin secretos transmitidos por defecto. |
| T29 | F12 | Verificada en este equipo: instalación A → B → desinstalación. | [Hash de carga útil NSIS, registro y bóveda intacta/reabrible](../docs/verificacion-ciclo-instalador.md). |
| T30 | F12 | Control /NS verificado; causa del episodio inicial y cierre de revisión pendientes. | [Comparación con/sin /NS, limpieza y datos conservados](../docs/verificacion-opciones-instalador.md). |
| T31 | F12 | Publicar y verificar canal privado GitLab con firma de producción. | Descarga real, permisos individuales, firma/versión y rechazo de alteraciones. |
| T32 | F12 | Integrar aprobación de actualización y recuperación en clientes. | Cancelación, fallo, reinicio seguro y continuidad de datos. |
| T33 | F13 | Ejecutar matriz integrada de beta con los paquetes candidatos. | Máquina limpia, teléfono físico y escenarios de pérdida/recuperación. |
| T34 | F13 | Cerrar hallazgos, accesibilidad y documentación de entrega. | Sin críticos/altos abiertos; limitaciones y recuperación documentadas. |
| T35 | F14 | Implementar registro/recuperación/exportación/eliminación multiusuario. | Aislamiento por todas las rutas y propietario único por bóveda. |
| T36 | F14 | Preparar operación, abuso, incidentes y lanzamiento público controlado. | Carga, restauración, reversión y revisión de seguridad/privacidad. |

## Puertas de revisión

- [ ] Línea base trazable y decisiones de arquitectura cerradas: F0–F1.
- [ ] Bóveda y recuperación verificadas en cliente real: F2–F5.
- [ ] Acceso remoto, compartición y capacidades de navegador/proveedor comprobadas: F6–F11.
- [ ] Instalación y distribución completas, conservando datos: F12.
- [ ] Beta privada aceptada con evidencia integrada: F13.
- [ ] Cuentas y operación pública aceptadas antes de abrir registro: F14.
