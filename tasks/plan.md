# EYRAX Password Studio — Plan completo de trabajo

Actualización de ejecución: T12 (entrega Android 0.1.12) y T29 (ensayo instalado local) tienen evidencia en [lista de tareas](todo.md). Las descripciones de punto de partida se conservan como línea base; no implican que esos dos incrementos sigan pendientes. T13–T14 y T30–T32 conservan sus límites.

Versión: 2026-12-11, revisión 1. Coordinación e integración: Codex; ejecución conjunta con Claude según [plan conjunto](plan-conjunto.md). Este documento ordena el trabajo pendiente; no declara completada la beta ni sustituye la especificación RF-01 a RF-12.

## Objetivo y límites que deben conservarse

Construir un gestor independiente de contraseñas: bóveda cifrada local, escritorio Windows con Tauri/Rust, Android Kotlin y sincronización futura mediante ASP.NET Core y PostgreSQL. El piloto será privado; la arquitectura debe permitir cuentas públicas después de superar las pruebas de aislamiento y operación.

- Cada bóveda tiene un propietario único. Compartir concede lectura de elementos autorizados, no edición ni copropiedad.
- El generador incorpora tres referencias sin atribuirles entropía secreta. La aleatoriedad procede del sistema.
- Una propuesta no cambia la contraseña vigente. Confirmar que se cambió en el sitio y guardar son pasos explícitos.
- Bitwarden es una integración opcional de importación; no es la base ni una dependencia de disponibilidad.
- USB y respaldos contienen datos cifrados. El servidor de sincronización recibe sobres cifrados.
- GitLab será origen de código y distribución. Publicar código no equivale a tener actualización automática funcionando.
- Hasta cerrar seguridad y recuperación se usan únicamente datos ficticios. No hay una auditoría independiente completa de EYRAX.
- Gemini no tiene entregables asignados en este plan. No se atribuye trabajo a una conexión que no se haya verificado.

## Punto de partida real

| Área | Situación de partida |
|---|---|
| Núcleo | Rust, instantáneas cifradas `.eyrax`, CRUD, organización, propuestas, historial, papelera, respaldo y TOTP con pruebas por incremento. |
| Cifrado | Argon2id y XChaCha20-Poly1305 de bibliotecas existentes. La auditoría histórica de una biblioteca no certifica el formato ni toda la aplicación. |
| Escritorio | Tauri con interfaz HTML/CSS/JavaScript y puente Rust. React/TypeScript figura en el diseño inicial, pero no describe el frontend implementado actualmente. |
| Persistencia | Instantáneas; SQLite cifrado y su migración constan como trabajo arquitectónico pendiente. |
| Android | APK local 0.1.11, interfaz Kotlin y núcleo Rust mediante UniFFI. Hay cambios posteriores del puente que todavía no están en un APK nuevo. |
| Servicio | ASP.NET Core/PostgreSQL, pruebas locales de HTTPS, permisos, operaciones idempotentes, conflictos e invitaciones. Identidad y despliegue de producción pendientes. |
| Navegador | Extensión experimental y conector con pruebas en Opera GX sobre sitio sintético. Opera estándar y otros navegadores no están certificados. |
| Distribución | Instaladores MSVC de ensayo 0.1.1-test.1 y test.2, firmas de actualización verificadas con clave de prueba. El ciclo de instalación/actualización/desinstalación no está cerrado. |

La evidencia y sus límites se detallan en el archivo de estado que acompaña a este plan. Los documentos antiguos de reparto y varios párrafos históricos de README/estado no deben tomarse como un inventario actualizado de producto terminado.

## Orden de ejecución y fases

Cada fase contiene tareas de la lista `tasks/todo.md`. Se ejecutan en cambios pequeños, con archivos acotados y comprobaciones propias. Las dependencias indican qué debe estar disponible; no autorizan omitir capacidades del alcance original.

### F0. Consolidar línea base y seguimiento

**Depende de:** ninguna. **Tareas:** T01–T02.

Inventariar fuente, paquetes, versiones, modificaciones locales, registros de pruebas y estado publicado. Distinguir el frontend real del diseño inicial y resolver la decisión de persistencia antes de cambiar formato. Alinear documentos históricos, contratos y ADRs sin borrar evidencia anterior.

**Aceptación:** existe una matriz RF-01–RF-12 con evidencia y pendientes; cada paquete tiene versión y hash; las diferencias entre código, pruebas, instaladores y APK están identificadas.

**Verificación:** lectura de manifiestos y recibos, revisión de diferencias y cotejo con GitLab. No sumar como pruebas nuevas las repeticiones de un mismo caso.

### F1. Cerrar seguridad del formato y las claves

**Depende de:** F0. **Tareas:** T03–T04. **Cubre:** RF-01 y todas las fronteras criptográficas.

Revisar derivación, cabeceras autenticadas, generación de claves/nonces, límites de archivos y tratamiento de secretos. Completar formato versionado, compatibilidad, migración y recuperación frente a escritura interrumpida o instantánea antigua. Mantener separadas identidad de cuenta, clave de bóveda y autorizaciones de dispositivo.

**Aceptación:** claves erróneas, alteraciones, truncamientos y formatos no admitidos fallan sin pérdida; el guardado y la recuperación tienen pruebas de fallo; una revisión independiente evalúa la implementación exacta antes del uso con credenciales reales.

**Verificación:** vectores y pruebas negativas del núcleo, pruebas de archivos reales y revisión del modelo de amenazas y dependencias. Un escáner sin avisos no sustituye una revisión criptográfica.

### F2. Completar la bóveda de escritorio

**Depende de:** F0–F1. **Tareas:** T05–T07. **Cubre:** RF-01, RF-02 y RF-04.

Cerrar creación, apertura, edición, búsqueda, movimientos, historial, papelera y varias bóvedas sin mezclar sesiones. Resolver la persistencia definitiva prevista, incluyendo SQLite cifrado y migración si se ratifica la arquitectura inicial; no declarar esa migración realizada. Verificar bloqueo, pausa del sistema, cierre con cambios pendientes y recuperación desde la interfaz real.

**Aceptación:** crear genera un archivo que se reabre; los errores no descartan una sesión válida; propuestas o revisiones obsoletas no se aplican; bloquear, cambiar de bóveda o cerrar conserva datos según la decisión explícita del propietario.

**Verificación:** núcleo, puente, IPC y recorridos WebView2 con selectores nativos, teclado y foco. Separar siempre pruebas con IPC simulado de pruebas del ejecutable real.

### F3. Terminar generador y aprobación

**Depende de:** F1–F2. **Tareas:** T08–T09. **Cubre:** RF-03 y RF-04.

Completar reglas por sitio y restricciones de caracteres, lotes y modo memorable previstos. Conservar las tres referencias y la aleatoriedad segura. Mantener el flujo sugerida → seleccionada → pendiente de cambio → confirmada → guardada, con cancelación, errores y recuperación de propuestas protegidas.

**Aceptación:** cada resultado cumple su política; las referencias no aumentan artificialmente la estimación de entropía; previsualizar, cancelar o fallar no cambia la contraseña activa; solo la aprobación correcta de la revisión correspondiente permite el cambio.

**Verificación:** políticas y límites en Rust, propuestas caducadas/obsoletas, reanudación y recorrido gráfico de confirmación y guardado.

### F4. Respaldos, recuperación y USB

**Depende de:** F1–F2. **Tareas:** T10–T11. **Cubre:** RF-06.

Cerrar exportación, verificación y restauración gráfica con frase de recuperación independiente. Probar dos copias separadas, otro equipo y almacenamiento USB real. Mantener el archivo original ante cancelación, unidad retirada, escritura fallida o destino existente.

**Aceptación:** una copia se autentica antes de adoptarse; una frase errónea o archivo alterado no sustituye la bóveda; restaurar en otro equipo conserva elementos e historial; el procedimiento de pérdida de equipo es reproducible.

**Verificación:** pruebas de archivos, selectores nativos, errores de proveedor de documentos Android, USB físico y restauración cruzada. La prueba de un archivo local no acredita comportamiento ante desconexión física.

### F5. Completar y homologar Android

**Depende de:** F1–F4. **Tareas:** T12–T14. **Cubre:** RF-01–RF-04, RF-06 y RF-09.

Integrar cambios del motor/UniFFI y regenerar juntas las bibliotecas ARM64/x86_64 y los enlaces Kotlin. Llevar revisión/importación de URI TOTP y QR al cliente y a un APK nuevo. Cerrar bloqueo, ciclo de vida, documentos, recuperación tras terminar el proceso y paridad de las funciones seleccionadas.

**Aceptación:** el APK entregado contiene los cambios que declara; se conserva información ante pausa y fallos; instalación y actualización mantienen identidad y firma; los flujos esenciales pasan en emuladores y en un teléfono ARM64 real.

**Verificación:** Rust móvil, Kotlin/JNA, instrumentación en API mínima 26 y API 36, cotejo de APK y bibliotecas, y pruebas físicas. No trasladar automáticamente al APK un resultado del puente Windows.

### F6. Cerrar sincronización de extremo a extremo

**Depende de:** F1–F2 y clientes de F5 para sincronización Android. **Tareas:** T15–T17. **Cubre:** RF-05.

Integrar un proveedor real de identidad, alta/revocación de dispositivos y entrega de claves autorizada. Unir clientes, API y PostgreSQL con HTTPS de confianza. Completar edición offline, reintentos, conflictos, comparación y resolución manual conservando originales y cambios pendientes.

**Aceptación:** dos equipos reales convergen sin pérdida; repetir una operación produce el mismo resultado; una revisión obsoleta no sobrescribe silenciosamente; revocar corta el acceso futuro del dispositivo; el servidor no recibe contraseñas en claro.

**Verificación:** casos de API/SQL, cortes de red, reinicio, paginación, revocación y conflictos combinados con ventanas reales. Mantener certificados efímeros y emisores sintéticos exclusivamente en pruebas.

### F7. Compartición de solo lectura

**Depende de:** F1 y F6 para entrega remota. **Tareas:** T18–T19. **Cubre:** RF-07.

Completar concesión por elemento, destinatario, vencimiento y revocación; verificar claves limitadas y ausencia de escritura. Cerrar el recorrido propietario → servicio → invitado con la interfaz y equipos distintos.

**Aceptación:** el invitado solo obtiene elementos concedidos y no modifica la bóveda; vencimiento/revocación detienen nuevas entregas; se explica que una copia ya descargada o leída no puede borrarse a distancia.

**Verificación:** permisos negativos, acceso cruzado, repetición y caducidad, API/PostgreSQL y clientes reales, sin afirmar revocación retroactiva de copias.

### F8. Auditoría, TOTP y QR

**Depende de:** F1–F2; F5 para móvil. **Tareas:** T20–T22. **Cubre:** RF-08 y parte de RF-09.

Completar auditoría local y catálogos de exposición con cancelación y rendimiento medido. Cerrar configuración/importación/retiro TOTP, validación estricta de URI y revisión de metadatos antes de aprobar. Probar lector PNG y, si se incorpora captura, permisos y ausencia de servicios externos de lectura de secretos.

**Aceptación:** la auditoría no altera contraseñas ni transmite su contenido; TOTP coincide con vectores conocidos y proveedores de prueba; QR/URI malformados o ambiguos se rechazan; editar o cancelar invalida aprobaciones anteriores.

**Verificación:** vectores RFC 6238, variantes admitidas, persistencia, reloj/pausa, PNG reales, ventana WebView2 y Android físico. La edad de una contraseña no fuerza una rotación automática.

### F9. Implementar passkeys

**Depende de:** F1 y decisiones de identidad de F6. **Tareas:** T23–T24. **Cubre:** parte pendiente de RF-09.

Separar passkeys para autenticarse en EYRAX de las credenciales externas gestionadas por el producto. Elegir e integrar APIs y bibliotecas mantenidas; definir registro, uso, recuperación, revocación y límites de sincronización sin inventar criptografía propia.

**Aceptación:** se verifican origen/RP ID, desafío, presencia/verificación del usuario y recuperación; una credencial no se acepta en otro origen; las capacidades reales de cada plataforma están documentadas.

**Verificación:** pruebas de protocolo y escenarios negativos, autenticadores de prueba y equipos/sistemas/navegadores reales. No declarar passkeys implementadas por disponer de TOTP o de un inicio de sesión OAuth.

### F10. Homologar extensión y conector

**Depende de:** F1–F3. **Tareas:** T25–T26. **Cubre:** RF-10.

Cerrar instalación reversible, emparejamiento, aprobación del propietario y autorrelleno en Opera y Opera GX. Verificar origen, documento, navegación, marcos y vencimiento de la autorización. Extender la matriz a Chrome, Edge, Firefox y Brave conforme al alcance inicial y documentar diferencias.

**Aceptación:** ningún relleno ocurre sin autorización válida ni en otro origen; bloquear/revocar invalida la entrega; instalar o retirar el conector no deja acceso activo; cada navegador declarado tiene evidencia propia.

**Verificación:** sitios sintéticos y amenazas de phishing/iframe/navegación, mTLS, versión instalada de extensión y puente, y recorrido manual completo. Opera GX no acredita Opera estándar ni los demás navegadores.

### F11. Integraciones externas independientes

**Depende de:** F1–F4. **Tareas:** T27–T28. **Cubre:** RF-11.

Completar la matriz de formatos/proveedores: importación, exportación, TOTP, passkeys y escritura son capacidades distintas. Probar entradas malformadas y migración a una bóveda autónoma. Tratar n8n u otras automatizaciones como conectores opcionales con alcance explícito; no entregarles secretos por defecto.

**Aceptación:** desconectar un proveedor no impide abrir la bóveda; un fallo de importación conserva la sesión original; ninguna integración promete migrar tipos que no ha probado; el usuario conoce dónde quedaría un archivo de exportación.

**Verificación:** fixtures sintéticos, límites, duplicados, reversibilidad y muestras autorizadas por proveedor. No asumir compatibilidad con todos los gestores por importar JSON de Bitwarden.

### F12. Instalación y actualizaciones desde GitLab

**Depende de:** F1–F2. **Tareas:** T29–T32. **Cubre:** distribución de escritorio y Android.

Terminar el ciclo A → B de instalación y desinstalación de ensayo, comparando el binario NSIS correcto y conservando una bóveda cifrada. Resolver y reproducir la observación de accesos directos/instancia abierta antes de repetir una actualización que pueda cerrar procesos. Integrar después el canal en el cliente con revisión y aprobación, sin perder cambios pendientes.

Preparar claves de publicación fuera del repositorio, acceso individual al proyecto privado, paquetes y manifiestos firmados, versiones y comprobación tras publicar. Cerrar el procedimiento de actualización Android con identidad/firma estables. Mantener separados minisign, Authenticode y firma APK.

**Aceptación:** una versión instalada se actualiza desde el proyecto autorizado, rechaza alteraciones y versiones no válidas, respeta la cancelación y conserva la bóveda; una descarga privada funciona sin token compartido incrustado; la recuperación de una instalación fallida está probada.

**Verificación:** instalador real, archivos/registro antes y después, firma/versión/hash de paquete y carga útil, desconexión, reintento y aprobación nativa. Las pruebas locales de descarga y una firma de ensayo no acreditan un canal GitLab operativo.

### F13. Cerrar beta privada

**Depende de:** capacidades comprometidas de F0–F12. **Tareas:** T33–T34.

Ejecutar una matriz integrada con los mismos paquetes candidatos, en una máquina limpia y un teléfono real. Cubrir pérdida de equipo, restauración, revocación, conflictos y actualización. Consolidar incidencias, documentación humana y técnica, accesibilidad y diagnóstico sin secretos.

**Aceptación:** los requisitos incluidos en la beta tienen evidencia de extremo a extremo; no quedan fallos críticos/altos sin resolver; versión, limitaciones y procedimiento de recuperación se entregan junto al paquete. Toda exclusión de alcance necesita una decisión expresa, no un porcentaje de avance.

**Verificación:** matriz trazable de RF y puertas de seguridad, recorrido de usuario, revisión independiente y comprobación de los binarios exactos entregados.

### F14. Cuentas públicas multiusuario y lanzamiento

**Depende de:** F6–F7, F9 y F13. **Tareas:** T35–T36. **Cubre:** RF-12 y cierre público de v1.

Implementar registro, recuperación de cuenta, autenticación, exportación/eliminación y controles de abuso. Mantener aislamiento por usuario/bóveda/dispositivo y propietario único por bóveda. Añadir operación del servicio, migraciones, respaldos, observabilidad sin secretos, respuesta a incidentes y publicación controlada.

**Aceptación:** un usuario no accede a datos de otro por ninguna ruta; exportación/eliminación/recuperación funcionan; no se abre registro público antes de superar controles y revisión; existe procedimiento de despliegue y reversión verificado.

**Verificación:** pruebas de aislamiento y abuso, carga, restauración operativa, incidentes simulados y revisión de privacidad/seguridad aplicable al despliegue. No se considera terminada esta fase por tener un servidor de pruebas local.

## Prioridad inmediata

1. Consolidar el ensayo del instalador: archivos A presentes, carga útil verificada y bóveda ficticia intacta; ciclo detenido antes de actualizar/desinstalar, con observación de accesos directos/instancia abierta pendiente de explicación.
2. Cerrar recuperación y selectores reales de escritorio; probar el lector QR en ventana nativa.
3. Integrar los cambios móviles en un APK nuevo y comprobar un teléfono ARM64.
4. Completar identidad y sincronización entre equipos; terminar distribución privada GitLab.
5. Ejecutar passkeys, compatibilidad de navegador/proveedores y cierre de beta; después habilitar cuentas públicas cuando cumplan sus puertas.

## Reglas de cierre y de evidencia

- Para cada tarea: problema, cambio acotado, criterio observable, comprobación y resultado conservado. Ante fallo, diagnosticar la causa antes de corregir o repetir.
- Las pruebas automatizadas, renderizadores simulados, emuladores, ventanas reales y dispositivos físicos son niveles distintos; el informe debe identificarlos.
- No convertir una compilación, firma o escáner sin avisos en una aprobación de todo el producto.
- No duplicar el número de casos por ejecutarlos en dos toolchains. No sumar baterías históricas como si fueran una única ejecución actual.
- Conservar el historial de planes e informes. Registrar cambios de decisiones en ADRs y mantener compatibilidad de datos.
- Publicar cambios autorizados en GitLab con cotejo de contenido. No mezclar claves privadas, tokens ni bóvedas reales con entregables.
- Actualizar Graphify con el código pertinente; subir grafo, informe y HTML a una versión nueva de la carpeta privada de Drive indicada y verificar su carga.

## Riesgos principales

| Riesgo | Tratamiento y evidencia de cierre |
|---|---|
| Pérdida de bóveda o cambios pendientes | Guardados protegidos, respaldos independientes, pruebas de interrupción, recuperación y cierre/actualización con cambios. |
| Exposición de claves o semillas | Fronteras mínimas, errores sin secretos, permisos por recurso, análisis de memoria/logs y revisión independiente. |
| Conflictos o instantáneas antiguas | Revisiones e idempotencia, resolución explícita, detección de retroceso y prueba entre equipos. |
| Distribuir una versión no probada | Manifiesto, firma, hash y matriz del paquete exacto; canal desactivado hasta superar el recorrido real. |
| Divergencia Rust/Kotlin/APK | Regenerar y cotejar biblioteca y enlaces como una unidad; no atribuir al APK cambios solo existentes en fuente. |
| Confundir copia compartida con control remoto | Permisos de lectura y revocación de nuevas entregas, sin prometer borrar copias recibidas. |
| Documentación que exagera el avance | Matriz con evidencia, pendientes y fecha; separar informes históricos de observaciones actuales. |

## Fuentes de este plan

Especificación `docs/EYRAX_Especificacion_IA.md`, modelo de amenazas, ADRs, `docs/estado-beta.md`, informes de verificación de cada incremento, manifiestos de clientes/servicio y recibos locales del ensayo de instaladores. El informe de estado adjunto señala las contradicciones históricas que deben corregirse. No se ejecutó una batería completa nueva para redactar estos documentos.
