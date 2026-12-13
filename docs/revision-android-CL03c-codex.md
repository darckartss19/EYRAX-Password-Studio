# C10: revisión e integración de CL03-b/c

Fecha: 2026-12-11. Revisor: Codex. Cambio de Claude en el mismo repositorio. Es revisión de este incremento, no revisión global ni aceptación de beta.

## Resultado

CL03-b conserva el fallo anterior: API 26 7/8. CL03-c añade un ajuste de foco y alcanza **8/8 en API 26 y 8/8 en API 36**. La sonda genérica obtiene **5/5 en cada una de tres rondas por API**. La prueba URI original y los tres casos recreación/rotación/Home siguen separados. No se omitió el caso que fallaba.

Codex inspeccionó los registros completos con `work/verify-cl03c-evidence.ps1`: exige ocho nombres distintos con estado de éxito y cierre `OK (8 tests)`, y cinco para cada sonda; rechaza errores y resultados incompletos. Como control negativo, rechazó la suite CL03-b de API 26. El recibo es `work/CL03c-independent-evidence.json`. Los cuatro XML de Kotlin contienen **15 casos, cero fallos, errores u omitidos**. La compilación de Claude registra lint y construcción final satisfactorios.

Estos resultados proceden de ejecuciones de **Claude**. Codex realizó un cotejo independiente de registros, fuente, artefactos y firma; **no volvió a ejecutar la instrumentación**. No sumar las sondas repetidas como escenarios de producto distintos ni presentar los quince casos Kotlin como pruebas físicas.

## Cambio revisado

El diff de `MainActivity.kt` frente a la fuente publicada añade únicamente el ajuste de foco y su cancelación al pausar. En SDK menor que 28 programa una comprobación un segundo después de reanudar. Si la actividad sigue visible, sin diálogos propios y sin foco, alterna FLAG_NOT_FOCUSABLE y lo retira 100 ms después. La retirada se mantiene aunque la actividad se pause durante ese intervalo. No se cambia FLAG_SECURE, limpieza al pausar, exclusión de autocompletado, formato cifrado, aprobación manual ni contrato Rust.

La sonda genérica reproduce el disparador fuera del código de diálogo de EYRAX. Es evidencia de interacción con foco/plataforma; no demuestra que todos los posibles defectos sean externos a la app. Se acepta el ajuste para continuar la beta experimental en los dos emuladores probados. R1 queda resuelto para ese caso de recreación en API 26; R2 queda resuelto mediante pruebas independientes. T13 permanece abierto por sus otros criterios.

La separación de casos conserva ayudantes existentes en el archivo de pruebas, que supera 1000 líneas. Se tolera en esta entrega para no mezclar extracción de infraestructura con la regresión de foco; queda una mejora estructural posterior. La sonda es diagnóstico y no está en el controlador de ocho pruebas.

## Identidad comprobada

| Artefacto | SHA-256 |
|---|---|
| `MainActivity.kt` final | `99ECF12E5D4CFB6D304F0B3CDC521A90C83885D22298CC84A69EE93BE3754B2A` |
| `LocalVaultFlowTest.kt` | `77E4C1A7DAF84A7FAD3BAAD97B87E4C2770C8D935FCC8C4BC2F803764B642689` |
| `FocusProbeTest.kt` | `BB676FBD203F3A904D7A84F5B9CDC07C26B7E17E94C1417DB267A03C57C241BB` |
| APK principal CL03-c | `4508857FDC13F7E151894231FF7F205AD3B1B6F98C975982D85D2E64BE6676F9` |
| APK instrumentado | `0A418AC4FC94A199A86BE29431F551A1779F775AC328DA03175F5C5FD3B33A49` |

Ambos APK archivados en `work/claude-cl03c-final/`. Codex ejecutó nuevamente `apksigner verify --print-certs` y `zipalign -c -P 16 4`: salidas 0. Comparten certificado **Android Debug**, SHA-256 `08c3e41931b1e3bacd91f83450f5b6efc14dea1a718da651871d2bbaf544121d`. No es firma de producción.

`aapt2 dump badging` confirma versión 13/0.1.12-local, minSdk 26, targetSdk 36, ABI arm64-v8a/x86_64 y ausencia de INTERNET. Sigue siendo una versión compartida con APK de contenido anterior: identificar por hash y no promover como versión pública nueva. Claude registra el mismo APK principal instalado en ambos emuladores; al intentar Codex cotejarlo por ADB, ya estaban apagados. No se afirma una extracción independiente de los instalados. El servidor ADB aislado iniciado para esa consulta se cerró sin dispositivos conectados.

## Límites y siguiente porción

- Tres rondas reducen la probabilidad de un pase casual; no prueban ausencia de carreras.
- API 27, teléfono físico, otros relanzamientos de sistema y transiciones durante los 100 ms del ajuste no se homologaron específicamente.
- Muerte real de proceso, QR/documentos restantes y actualización física conservan sus tareas. La suspensión en memoria no acredita recuperación tras terminar el proceso.
- No se cambiaron cuotas, planes ni servicios pagados. Los cambios se integran en las ramas de revisión; no se fusionan a main ni se activa un actualizador de producción.

Evidencia del autor: [CL03-b/c](verificacion-android-totp-uri-ciclo-vida.md). Identidad y versiones anteriores: [C08](verificacion-linea-base-C08.md).

Mapa Graphify v8: 2648 nodos, 5814 aristas y 146 comunidades; [grafo, informe y HTML en carpeta privada](https://drive.google.com/drive/folders/19NmdfIbKbQEoi_Eo9qA40JiTG5RmzqN9). Cinco archivos verificados por hash, tamaño y permisos; versiones anteriores conservadas. Extracción AST local sin backend pagado.
