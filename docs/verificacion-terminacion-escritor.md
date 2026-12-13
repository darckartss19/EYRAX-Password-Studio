# Terminación abrupta del escritor — C07, 2026-12-11

Avance parcial T04 mediante pruebas nuevas. No cambia el código de producción del guardado C06, el formato ni las interfaces. Se termina exclusivamente un proceso hijo creado y retenido por la propia prueba, con rutas temporales y credenciales ficticias.

## Escenarios efectivamente probados
El padre prepara una bóveda cifrada válida de revisión 0 y genera una propuesta ficticia que confirma para producir una candidata diferente de revisión 1. El hijo ejecuta el helper real write_verified_file sobre esos bytes cifrados. Un marcador por stdout sincroniza el punto observado; el hijo espera en un pipe hasta que el padre lo termina con su objeto Child, no buscando ni cerrando procesos ajenos.

| Momento de terminación | Resultado comprobado |
|---|---|
| Tras escribir/sincronizar el temporal, dentro del verificador y antes de publicar | El destino nuevo permanece ausente. La instantánea anterior conserva sus bytes y se reabre con la contraseña ficticia original. Queda un único temporal abandonado, idéntico a la candidata cifrada; no se ejecutó el destructor del hijo. |
| Después de publicar la candidata completa | La instantánea anterior no cambia. La candidata conserva todos sus bytes, se reabre, tiene revisión 1 y contiene la propuesta ficticia confirmada, diferente de la anterior. No queda temporal adicional. |

El padre limita a 20 segundos la espera de la señal y retiene un guard que termina/espera a su hijo si una aserción falla. Los temporales de prueba se crean bajo TEMP/TMP de work/runtime-temp y el padre limpia su propio directorio al finalizar. No se toca una bóveda del usuario.

## Resultados
Comando dirigido: cargo test --locked --manifest-path outputs/EYRAX/Cargo.toml -p eyrax-vault --lib storage_tests -- --test-threads=1.

7 pruebas aprobadas, 0 fallos. El runner muestra 1 omitida: crash_writer_subprocess es el fixture interno que no se ejecuta por sí solo; las dos pruebas padre lo invocan con --exact y --ignored, esperan su marcador y lo terminan en cada fase. No es un caso de aceptación faltante ni se suma como otra prueba aprobada. Los cinco controles de C06 se ejecutaron junto con los dos nuevos.

Clippy: cargo clippy --locked --manifest-path outputs/EYRAX/Cargo.toml -p eyrax-vault --all-targets -- -D warnings, salida 0. Formato aplicado. Al cambiar únicamente pruebas, no se repitió toda la suite del workspace de C06; aquel resultado de 145 aprobadas/7 arneses omitidos pertenece a ese incremento anterior y no se suma a esta ejecución.

Evidencia local: work/C07-storage-process-final-tests.log y work/C07-clippy.log. La primera ejecución también pasó, pero se reforzó la preparación para que la candidata tuviera revisión y contraseña distintas; el resultado citado es el de la versión final.

## Límites
Esto prueba terminación de un proceso escritor sobre el filesystem local Windows, no un corte eléctrico, disco averiado ni retirada de USB. No cubre matar durante cada escritura de bytes, pérdida del directorio en caché, proveedores de documentos Android o restauración en otro equipo. T04 sigue abierta por esas fronteras y la revisión de seguridad independiente. No se afirma auditoría criptográfica nueva ni aprobación global de beta.

## Coordinación con Claude
Las correcciones R1/R2 fueron enviadas directamente en la sesión existente EYRAX Password Studio de Claude Code y quedaron visibles como mensaje 19. Claude confirmó recepción en tasks/coordination/claude.md y amplió T13.lock para el controlador Android. Sigue siendo propietario de sus archivos; Codex no los editó ni publica una corrección Android sin entrega comprobada. Se mantuvieron las cuotas y planes existentes, sin crear otra sesión o activar APIs de pago.
Mapa v7: 2643 nodos, 5803 aristas y 135 comunidades, actualizado localmente y subido a Drive privado con grafo, informe, HTML, notas y manifiesto. Cinco archivos verificados por tamaño/SHA-256 y permisos: https://drive.google.com/drive/folders/1RhsklZthFfpi32Kf0rgZ6Q9DIAaHr90e. La instantánea incluye trabajo Android aún no aceptado; el informe lo indica expresamente. Versiones anteriores conservadas.
