# Plan conjunto Codex y Claude — 2026-12-11

## Objetivo común
Completar y verificar EYRAX Password Studio conforme a RF-01–RF-12 y las fases F0–F14 de tasks/plan.md. Codex y Claude trabajan independientemente en el mismo directorio canónico, con archivos asignados y evidencia reproducible. La revisión conjunta global ocurre cuando el usuario la solicite; las pruebas de cada cambio son obligatorias desde ahora. La beta sigue incompleta.

Directorio único: F:\gpt\2026-11-10\referenced-chatgpt-conversation-this-is-an\outputs\EYRAX
No clonar otra implementación ni abrir worktrees para este flujo. Los respaldos y paquetes no son otro proyecto. No cambiar de rama mientras el otro tenga trabajo activo: ambos comparten índice y HEAD.

## Continuidad y presupuesto
Sin fecha límite significa continuar por entregables mientras la sesión y la cuota lo permitan, sin prometer ejecución perpetua. Conservar los límites existentes. No comprar créditos, ampliar planes, contratar servicios, usar APIs facturadas ni lanzar ciclos automáticos de agentes. Cada asistente consume su propia cuota; no puede garantizarse coste cero ni eliminar el consumo de suscripciones. No iniciar dos compilaciones pesadas simultáneas. No modificar cuotas desde herramientas. Registrar interrupciones y reanudar con la última evidencia.

## Reglas para compartir carpeta
1. Antes de editar, leer AGENTS.md, CLAUDE.md, este plan, tasks/todo.md y tasks/coordination/claims.json. Revisar el diff y las modificaciones ajenas.
2. Reclamar una tarea con creación exclusiva de tasks/coordination/Txx.lock (FileMode.CreateNew o equivalente). Dentro: agente, tarea, fecha, archivos concretos y estado. Si ya existe, no editar esos archivos. No borrar un bloqueo ajeno por antigüedad: confirmar liberación por mensaje/registro.
3. La asignación de la tabla es exclusiva; un cambio que cruce áreas requiere una entrega escrita y liberación del propietario. No revertir trabajo ajeno. Contratos, formato de bóveda, dependencias y archivos raíz se cambian secuencialmente por Codex después de documentar el impacto.
4. Cada agente escribe su registro en tasks/coordination/codex.md o claude.md, con tarea, archivos, comandos, resultados y pendientes. No editar simultáneamente el registro del otro ni el plan maestro.
5. Codex mantiene la lista canónica, integra y publica cambios seleccionados. Nada de git add ., reset --hard, clean o checkout destructivo. Claude no hace commits, push ni cambios del índice durante trabajo concurrente; entrega archivos y resumen para integración.
6. Una tarea solo termina con criterios de tasks/todo.md, evidencia y actualización de estado. Distinguir implementación, prueba simulada, prueba nativa y prueba física. Revisar localmente cada cambio; reservar la revisión global para la orden del usuario.
7. Usar solo datos ficticios, nunca subir bóvedas, claves privadas, tokens o credenciales. Mantener propietario único, compartición de lectura, aprobación manual y generador de tres referencias. No sustituir cifrado por diseño propio.
8. Si cambia el código y se regenera Graphify, conservar versiones y subir grafo, informe y HTML a la carpeta privada de Drive indicada en AGENTS global. Verificar carga. GitLab continúa como origen previsto de actualizaciones, aún sin canal de producción verificado.

## Reparto completo
Los criterios, dependencias y pruebas de cada Txx siguen en tasks/todo.md y tasks/plan.md. Esta tabla añade responsable y área; antes de ejecutar se concreta una porción de hasta unos cinco archivos en su bloqueo.

| Tareas | Responsable | Área exclusiva / entrega |
|---|---|---|
| T01–T02 | Codex | Línea base, ADRs y decisiones de frontend/persistencia. |
| T03–T04 | Codex | crates/vault: formato, claves, recuperación; revisión independiente posterior pendiente. |
| T05–T07 | Codex | apps/tauri, apps/desktop, crates/desktop-session: CRUD, sesiones, persistencia. |
| T08 | Codex | Generador en núcleo y políticas. |
| T09 | Codex | Propuestas y confirmación; la parte móvil se entrega a Claude tras fijar contrato. |
| T10–T11 | Codex | Respaldo/recuperación de escritorio y USB; hardware real pendiente. |
| T12–T14 | Claude | apps/android y crates/mobile: ABI, APK, URI/QR, ciclo de vida; teléfono físico solo si está disponible. No editar crates/vault. |
| T15–T17 | Claude | services/sync: identidad, sincronización, operación; clientes desktop y contratos se solicitan a Codex. |
| T18–T19 | Claude | Autorización de lectura y revocación en servicio; núcleo propietario de Codex. |
| T20 | Codex | Auditoría local del núcleo y escritorio. |
| T21 | Claude | Homologación TOTP Android; hallazgos del núcleo se entregan a Codex. |
| T22 | Codex | URI/PNG escritorio; Android corresponde a T13 de Claude. |
| T23–T24 | Codex | Contratos y primera capacidad passkeys; integración Android se asignará por escrito a Claude. |
| T25–T26 | Claude | extensions/browser: Opera/GX y otros navegadores; conector fuera de esta ruta se solicita a Codex. |
| T27–T28 | Codex | Importación/exportación e integraciones. |
| T29–T32 | Codex | Instaladores, firmas y canal GitLab. No cerrar una instancia del usuario para ensayar. |
| T33 | Codex | Matriz integrada, cuando existan paquetes de ambos y el usuario pida revisión conjunta. |
| T34 | Codex | Cierre global de hallazgos/documentación; cada autor corrige su área. |
| T35–T36 | Claude | Multiusuario y operación del servicio después de dependencias; no habilitar registro público sin aceptación. |

## Primeras entregas independientes
- Codex C01: cotejar línea base T01 y preparar el cierre del ensayo T29–T30 sin tocar una sesión abierta. Resultado: diferencias y pasos seguros reproducibles. No afirmar ensayo completado.
- Claude CL01: leer estado y comprobar T12–T13 contra fuente y APK. Primero entregar inventario en tasks/coordination/claude.md; después implementar una porción móvil con bloqueo y pruebas API 26/36 disponibles. Si falta SDK/emulador, registrar la limitación y avanzar con pruebas disponibles.
- Claude CL02: tras CL01, tomar la siguiente porción lista de su tabla respetando dependencias, sin esperar una revisión global para probar su propio trabajo.

## Comunicación real
La carpeta es el canal persistente: los archivos no demuestran que Claude los haya leído. Estado inicial de Claude: instrucciones preparadas, recepción y ejecución no verificadas. Sin conector activo no hay envío automático ni supervisión de su cuota. El usuario debe abrir esta carpeta en Claude y darle CLAUDE.md. Después ambos registran entregas y solicitudes aquí; Codex puede asignar nuevas porciones mediante ese registro cuando esté ejecutándose.