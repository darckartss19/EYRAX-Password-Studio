# EYRAX Password Studio — Estado y listado de avance

Actualización C10 posterior a C08: Claude entregó CL03-c con ajuste de foco, 8/8 en API 26 y 8/8 en API 36, más tres rondas de sonda por API. [Revisión independiente de evidencia, artefactos y límites](revision-android-CL03c-codex.md). Los estados CL03-b de abajo son históricos. T13 y beta integral permanecen abiertos.

Conciliación posterior C08: [fuente, paquetes y resultados actuales](verificacion-linea-base-C08.md). El APK entregado 0.1.12 y el APK de ensayo CL03-b tienen la misma versión, pero hashes distintos. CL03-b separó las pruebas: API 36 8/8, API 26 7/8; recreación sigue fallando. Claude investiga CL03-c. No presentar Android 8 ni T13 como cerrados. El detalle inicial de abajo es histórico y no sustituye estos informes posteriores.

Actualización posterior a la línea base: [ciclo instalado A → B → desinstalación verificado](verificacion-ciclo-instalador.md), sin cambios en la bóveda ficticia. [Android 0.1.12 de Claude](verificacion-android-totp-uri-apk.md) añade importación URI y aporta cinco escenarios por emulador API 26/36; pendientes teléfono físico, actualización de APK y ciclo de vida de la revisión. El inventario original que sigue se conserva como punto de partida; estos dos informes actualizan esas entregas.

Fecha de corte: 11 de diciembre de 2026. Este informe se preparó revisando documentos, fuente, recibos y registros disponibles. Las baterías citadas son históricas por incremento, principalmente del 6 de diciembre; no se ejecutaron de nuevo para escribir este informe.

## Lectura rápida

**El proyecto es una beta incompleta.** Hay núcleo cifrado, clientes de escritorio y Android, servicio y extensión experimental con pruebas concretas. Todavía no hay evidencia suficiente para declarar terminado todo el producto ni habilitado un canal automático de actualización.

No se asigna un porcentaje global: los módulos tienen niveles distintos de prueba y quedan funciones completas por implementar, especialmente passkeys y apertura pública multiusuario.

## Listado por requisito

| ID | Función | Cómo va | Qué existe y se ha comprobado | Qué falta para cerrarla |
|---|---|---|---|---|
| RF-01 | Bóveda independiente | Implementada parcialmente; núcleo y varios flujos probados | Archivo cifrado, creación/reapertura, bloqueo, CRUD, historial y papelera. Corrección de frase corta y archivo creado probada en escritorio. | Recorridos nativos completos, varias bóvedas sin mezclar sesiones, persistencia definitiva/SQLite y migración, revisión de seguridad integral. |
| RF-02 | Categorías, grupos y subgrupos | Implementada; validación final parcial | Jerarquía cifrada, edición, movimiento, búsqueda y navegación; pruebas de motor, puente y Android emulado. | Recorrido completo WebView2 y teléfono físico. |
| RF-03 | Generador con tres referencias | Implementado en versión básica | Aleatoriedad del sistema, tres referencias, longitud y modo alfanumérico, políticas guardadas al confirmar. | Políticas adicionales por sitio, lotes y modo memorable del alcance inicial. |
| RF-04 | Aprobación manual | Implementada; cierre integrado pendiente | Propuestas, descarte, confirmación, rechazo de revisiones obsoletas e historial; pruebas por capas y Android emulado. | Recorrido completo de ventanas/dispositivos reales y recuperación combinada ante interrupción. |
| RF-05 | Sincronización | Implementación de pruebas avanzada | Sobres cifrados, ASP.NET Core/PostgreSQL, idempotencia, conflictos, permisos y revocación; pruebas locales por HTTPS y puentes de cliente. | Proveedor real de identidad, aprovisionamiento de claves y recorrido con dos equipos físicos y clientes finales. |
| RF-06 | USB, respaldo y recuperación | Implementada parcialmente | Copias cifradas, verificación y frase independiente; restauración y selectores reales Android en emuladores. | Recorrido nativo de escritorio, USB físico, retirada durante escritura y restauración en otro equipo. |
| RF-07 | Compartición de lectura | Implementada parcialmente | Copias cifradas por entrada, destinatario, vencimiento y revocación; API/PostgreSQL y pruebas de puentes/formularios. | Recorrido combinado entre equipos e identidad de producción. La revocación no borra copias ya recibidas. |
| RF-08 | Auditoría de contraseñas | Implementada en versión local | Longitud, repetición y catálogo local de hashes; pruebas de privacidad y rendimiento de un catálogo sintético. | Catálogo/recorridos completos, cancelación de análisis largo y validación física móvil. |
| RF-09a | TOTP, URI y QR | TOTP implementado; integración QR parcial | Vectores RFC 6238, variantes admitidas, persistencia, formulario URI y lector PNG del motor. | Selector PNG en ventana real, integración móvil en APK nuevo y proveedores/dispositivos reales; cámara si se incorpora. |
| RF-09b | Passkeys | Pendiente de implementación y homologación | Diseño y requisitos identificados; no hay evidencia de capacidad completa. | Registro, uso, origen, presencia/verificación, recuperación, revocación y matriz de plataformas. |
| RF-10 | Extensión de navegador | Experimental | Opera GX, conector, emparejamiento/aprobación y autorrelleno sobre sitio sintético; instalación y retirada con pruebas. | Opera estándar, recorrido combinado con Tauri y homologación de navegadores adicionales. |
| RF-11 | Integraciones externas | Importación inicial implementada | Importación puntual de JSON de Bitwarden con datos sintéticos a una bóveda autónoma, incluyendo TOTP compatible. | Más proveedores/formatos, exportaciones y capacidades de escritura/passkeys verificadas separadamente. |
| RF-12 | Cuentas públicas multiusuario | Arquitectura parcial; producto público pendiente | Controles de API por propietario/bóveda/dispositivo y modo privado de propietario único. | Registro, identidad de producción, recuperación, exportación/eliminación por cuenta, abuso y operación pública auditada. |

## Estado por plataforma y entrega

### Escritorio Windows

- Tauri/Rust es el cliente principal. El frontend actual es HTML/CSS/JavaScript; React/TypeScript sigue figurando en el diseño inicial y necesita decisión explícita antes de una reescritura.
- Se conservan cliente anterior WinForms y herramientas de terminal; sus pruebas no acreditan por sí solas Tauri.
- El proyecto normal mantiene versión 0.1.0 y no activa el canal automático.
- Hay instaladores MSVC de ensayo 0.1.1-test.1 y 0.1.1-test.2, con identidad separada y firmas de actualización verificadas con clave de prueba. No tienen Authenticode de editor Windows.

### Ensayo de instalación: avance real y límites

La versión 0.1.1-test.1 se instaló durante el ensayo. En la inspección de archivos y registro hecha para este informe sigue presente esa versión. Una bóveda ficticia dentro de la carpeta de ensayo conserva su hash esperado.

La comparación inicial con el ejecutable de compilación falló porque Tauri cambia su marcador de tipo de paquete de `UNK` a `NSS`. Se añadió una comprobación de la transformación precisa y del SHA-256 de todo el archivo; el ejecutable instalado coincidió y cinco pruebas de esa comprobación pasaron.

El ensayo también observó accesos directos y una instancia de aplicación abierta. La causa no quedó resuelta; **no se atribuye a un fallo confirmado del instalador ni a una acción del usuario**. La inspección de ventana efectuada en aquel ensayo mostró la aplicación bloqueada. El registro de trabajo quedó en `first-installed-shortcut-check-failed`.

La versión test.2 se compiló y verificó, pero **no consta completada la actualización A → B ni la desinstalación**. No debe interpretarse el recibo de construcción `installed=false` como prueba de que no se haya instalado después: construcción y despliegue son registros distintos.

### Android

- Último APK identificado: 0.1.11-local, versionCode 12; minSdk 26 y targetSdk 36; ARM64 y x86_64.
- Hay evidencia de cuatro recorridos instrumentados en API 26 y los mismos cuatro en API 36. No son ocho escenarios distintos ni una prueba de teléfono físico.
- El puente móvil posterior para revisar/configurar URI TOTP tiene pruebas Rust/Kotlin, pero no se publicó un APK nuevo que lo incorpore.
- Siguen pendientes teléfono ARM64 real, incorporación de URI/QR al APK y cierre de paridad y ciclo de vida.

### Servicio y navegador

ASP.NET Core/PostgreSQL tiene contratos, migraciones y pruebas locales de permisos, concurrencia, idempotencia y conflictos. No acredita un despliegue de producción ni descubrimiento OIDC externo completado. Opera GX tiene evidencia específica de extensión/conector sobre sitio sintético; no debe extenderse esa conclusión a todos los navegadores.

## GitLab y actualizaciones

Proyecto: https://gitlab.com/eyrax-group/eyrax-password-studio. Última publicación acreditada por el recibo local revisado: commit `8a3e4b8bb172c0210140d2f13390a4eb824d0397`, rama `codex/beta-sync-2026-12-06-ezbyx`, propuesta !1. Esa referencia es evidencia histórica; no se afirma aquí que sea el HEAD remoto actual.

El backend opcional tiene dirección fija del proyecto, HTTPS, rechazo de redirecciones, límites de tamaño/tiempo, cancelación y verificación de firma/versión. Las pruebas de transporte usaron servidores HTTPS locales y credenciales ficticias.

**Pendiente:** paquetes/manifiesto publicados, acceso individual probado al proyecto privado, claves de producción, aprobación en el cliente y ciclo completo de instalación/recuperación. GitLab como repositorio no equivale a GitLab como canal de actualización operativo. Las mejoras locales del ensayo posteriores al recibo indicado deben revisarse y publicarse; este informe no presupone que ya estén en remoto.

## Resultados disponibles: alcance de cada evidencia

| Grupo | Resultado registrado | Lo que no demuestra |
|---|---|---|
| Actualizador/escritorio | 13 casos de actualización y 26 de escritorio, aprobados con GNU y con MSVC; Clippy aprobado. | No son 78 casos distintos ni una beta completa certificada. |
| Constructor MSVC | Seis pruebas de entradas del script aprobadas; firma/versión del instalador y rechazo de un byte alterado verificados. | No prueba actualización desde GitLab, Authenticode ni desinstalación final. |
| Carga útil NSIS | Cinco pruebas del comparador y coincidencia del ejecutable instalado después del cambio documentado del marcador. | No sustituye la firma del instalador ni resuelve la observación de accesos directos. |
| Puente móvil URI | 23 pruebas Rust móviles y 15 Kotlin registradas en su incremento. | No demuestra que esas APIs estén en el APK 0.1.11 instalado. |
| Android 0.1.11 | Cuatro escenarios pasados en cada API 26/36 y cotejo de paquetes. | No equivale a dispositivo ARM64 físico ni a todas las funciones futuras. |
| QR escritorio | Pruebas del lector, puente y formulario con simulación según sus informes. | Selector PNG nativo completo todavía no acreditado. |
| Dependencias | Auditorías puntuales y lockfiles documentados; permanece aviso de mantenimiento de `chrono` en el último bloqueo revisado. | No es un análisis de vulnerabilidades actualizado al 11 de diciembre ni una auditoría criptográfica independiente. |

## Lo que sigue, en orden

1. Consolidar el ensayo del instalador y explicar la observación de accesos directos/instancia abierta, sin cerrar sesiones ni descartar datos ajenos.
2. Completar actualización A → B y desinstalación, verificando la bóveda por hash y reapertura antes/después.
3. Cerrar recuperación/selectores reales del escritorio y la lectura QR nativa.
4. Integrar cambios móviles en APK y comprobar teléfono físico.
5. Cerrar identidad/sincronización real y canal privado de actualizaciones GitLab.
6. Completar passkeys, navegadores/proveedores pendientes y matriz integrada de beta.
7. Implementar y validar apertura pública multiusuario después de las puertas de seguridad y operación.

## Archivos de referencia

- Alcance: `docs/EYRAX_Especificacion_IA.md` y `docs/modelo-de-amenazas.md`.
- Decisiones: `docs/adr/0001-monorepo.md`, `0002-cifrado.md`, `0003-aprobacion.md`, `0005-puente-movil-rust.md` y `0005-gitlab-actualizaciones.md`. Existen dos ADR con número 0005; conviene normalizar el índice sin romper enlaces.
- Estado histórico: `docs/estado-beta.md`. Su frase «no se ha instalado» quedó superada por el ensayo posterior, pero no por un ciclo completo aprobado.
- Informes: `docs/verificacion-instalador-msvc.md`, `verificacion-descarga-gitlab.md`, `verificacion-android-creacion-boveda.md`, `verificacion-movil-totp-uri.md` y verificaciones por función.
- Evidencia local posterior: `work/installer-lifecycle-session.json`, `work/lifecycle-payload-A-verified.json`, `work/lifecycle-payload-tests.log`, `work/lifecycle-build-B.log` y recibos de paquetes.
- Nuevo plan completo y lista de trabajo: `tasks/plan.md` y `tasks/todo.md`. Se conserva el reparto antiguo como histórico; la ejecución actual es de Codex en solitario.

## Criterio de uso de este estado

«Implementado», «probado en una capa», «entregado en paquete», «instalado» y «aprobado de extremo a extremo» son estados diferentes. No se declara la beta completa, el canal automático activo, passkeys disponibles ni aptitud para credenciales reales por la sola existencia de fuente o de pruebas parciales.
