# Revisión de entregas de Claude — 2026-12-11

## Dictamen
CL01/CL01-b (inventario y URI TOTP Android) y CL02 (pruebas de lectura concedida) tienen evidencia cotejada y ya están integradas. CL03 de ciclo de vida permanece parcial; no se debe presentar como aceptación completa en Android API 26. Claude la declaró parcial, no ocultó el fallo y actualmente mantiene un bloqueo nuevo para investigar CL03-b.

Revisión de corrección, seguridad y mantenibilidad con las rúbricas de code-review-and-quality y Thermos, aplicadas manualmente. No se usaron agentes Cursor ni se afirma una auditoría independiente del producto. No se editó código de Claude bajo su bloqueo.

## Hallazgos de prioridad media

### R1 — API 26 no supera el nuevo escenario de recreación
Referencia: apps/android/app/src/androidTest/kotlin/studio/eyrax/android/LocalVaultFlowTest.kt:216, scenario.recreate() y comprobación posterior.

Los registros work/claude-cl03-api26-flow.log y flow4.log contienen fallo de la prueba totpUriIsReviewedBeforeSavingAndCancelLeavesNoAuthenticator. El segundo registra que el foco sigue en MainActivity EXITING después de 60 segundos. El informe de Claude recoge varias ejecuciones fallidas. API 36 tiene OK (5 tests), pero esa ejecución precede al último añadido diagnóstico de foco; no constituye una matriz final del mismo APK instrumentado actual.

Impacto probado: falta la aceptación del escenario de recreación en la plataforma mínima API 26. No se atribuye la causa a la app frente al emulador y no se afirma exposición de credenciales, pérdida de bóveda o fallo confirmado en teléfono físico. MainActivity coincide con la entrega previa en la instantánea revisada; el intento de cambiar animación fue revertido.

Acción: mantener el fallo como tal, contrastar recreación programada con rotación real/control sin diálogo y comprobar el foco en los dispositivos de prueba. Conservar FLAG_SECURE en el candidato de producto. Recompilar y pasar ambos emuladores con los mismos APK principal/instrumentado y hashes registrados antes de aceptar CL03.

### R2 — Un único caso encadena tres verificaciones y oculta cobertura tras el primer fallo
Referencias: LocalVaultFlowTest.kt:216–238. El escenario de recreación se insertó antes de Home y antes del flujo original de cancelación/confirmación/consulta TOTP. Cuando falla API 26 en recreate, Home y el resto ya no se ejecutan. El propio informe de Claude confirma esa falta de cobertura.

Acción: conservar la prueba URI original y separar recreación y segundo plano en escenarios independientes, con preparación/limpieza aisladas. Ajustar la cuenta del runner al número real de pruebas, sin saltar el caso que falla ni relajar sus comprobaciones. El archivo pasó de 978 líneas publicadas a 1032 en la instantánea observada; esta es una ocasión concreta para extraer los casos de ciclo de vida y compartir solo los ayudantes que necesiten. No se solicita una reescritura de toda la aplicación.

## Entregas anteriores cotejadas
- CL01-b: APK 0.1.12 SHA-256 190BB7A71E8F9F6284CF85DA991EC536EDEF483621A003E065E9430DC4976232, idéntico a las copias extraídas de API 26 y 36. Firma/alineación comprobadas de nuevo por Codex; versión 13, minSdk 26, target 36 y ambas ABI. Símbolos URI presentes en las bibliotecas y DEX. Informes XML: 15 pruebas Kotlin sin errores; logs anteriores: cinco escenarios por emulador. No se repitió instrumentación durante esta revisión para no interferir con CL03-b.
- Flujo URI: revisión previa sin mutación; confirmación deshabilitada hasta marcar aceptación; configuración con el mismo URI; bytes temporales limpiados en finally. FLAG_SECURE, exclusión de autocompletado y isSaveEnabled=false se conservan. La limitación del String en memoria está documentada y no se presenta como borrado garantizado de todas las copias.
- CL02: nuevo bloque rechaza lectura cruzada y escrituras de invitados, conserva el sobre recibido y separa revocación de concesiones. Codex volvió a ejecutar los cuatro bloques del servicio en ambos modos con .NET 10.0.16 durante C04. No cambia la lógica API/SQL. La corrección del handle de proceso no relaja el estado de salida del lanzador.
- El aviso NU1903 que descubrió Claude fue confirmado y corregido por Codex en C04; no es un fallo pendiente de esta revisión. No se validaron IdP real, servidor desplegado ni teléfono ARM64.

## Instantánea y alcance
MainActivity.kt observado: SHA-256 6AB26CD3AB408149C42C95ED27EC387D924DAD8E24C1F3A3C3877E75DF26E553. LocalVaultFlowTest.kt observado: 757069F0927459EF2085D81D7FFA24077DC1FFC000058802F789D3866DCD756B. El registro CL03 anterior cita otro hash de pruebas; los archivos siguen bajo T13.lock de Claude para CL03-b, por lo que esta revisión no congela ni aprueba sus cambios posteriores.

Después de la evaluación se revisaron los comentarios de PR GitHub #1 y MR GitLab !1: no había observaciones humanas/BugBot que añadir (GitHub vacío; GitLab solo notas de sistema). No se publicaron comentarios de revisión en nombre del usuario. Este informe y las tareas siguientes quedan en la misma carpeta para Claude.

La revisión no incluye aprobación global de la beta. El trabajo C06 de Codex sobre guardado es otro incremento; los paquetes Android 0.1.12 e instaladores anteriores todavía no lo contienen.