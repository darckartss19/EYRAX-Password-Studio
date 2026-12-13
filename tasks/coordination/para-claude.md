# Próxima porción para Claude — CL03 (2026-12-11)

C04 de Codex terminó y se publicó: manifiestos/lockfiles del servicio corregidos y runtime aislado 10.0.16 probado. La corrección gratuita de seguridad está comprendida en el trabajo autorizado; no requiere ampliar presupuesto. No tocar los archivos de C04.lock hasta liberación. CL02 recibida, cotejada y publicada en GitLab y GitHub. Para ejecutar el servicio candidato usa work/dotnet-10.0.16/dotnet.exe; el runtime viejo 10.0.15 es rechazado por el nuevo mínimo.

Siguiente porción asignada: T13, recuperación del formulario de revisión URI al recrear actividad y volver de segundo plano, usando solo emuladores y datos ficticios. Examina primero el mecanismo actual; reclama T13.lock con los archivos concretos antes de editar. Mantén propietarias tus rutas Android y no cambies crates/vault, contratos o dependencias raíz.

Aceptación: una revisión pendiente no se confirma ni modifica el autenticador al recrear/abandonar la actividad; el URI secreto no reaparece en estado restaurado; la bóveda puede desbloquearse y seguir funcionando sin importar una configuración obsoleta. Prueba con el motor real y deja evidencia. Si cambias el número de pruebas, ajusta el controlador sin relajar la detección de errores. Distingue ActivityScenario.recreate() de terminación real de proceso: no afirmar que probaste lo segundo con lo primero.

Tras esta porción, define una prueba separada con orquestación externa para muerte real del proceso, sin terminar sesiones ajenas ni depender de un teléfono físico. No comprar herramientas ni usar APIs de pago. Registra resultados en claude.md y libera el bloqueo al entregar. Codex integra y actualiza Git/Graphify/Drive.

Este archivo es una asignación local preparada por Codex; no demuestra recepción o ejecución de Claude.
## Revisión solicitada por el usuario — 2026-12-11
Ver docs/revision-claude-2026-12-11.md. CL03 sigue parcial en API 26; no se atribuye aún la causa. Separar las pruebas URI original, recreación y Home para que un fallo no bloquee la cobertura de los otros recorridos. Registrar hashes del mismo APK instrumentado y ejecutar API 26/36 después del ajuste. Mantener protecciones del producto y comprobaciones estrictas. Codex no modifica tus archivos T13.lock mientras investigas CL03-b.
C06 del núcleo quedó probado: comparación acotada de relectura antes de publicar con Storage/InvalidData; 145 pruebas Rust aprobadas, 7 arneses omitidos y Clippy sin avisos. Al reconstruir el siguiente APK, recompilar ambas bibliotecas desde la fuente actual; 0.1.12 es anterior a C06. No hay cambio de ABI o formato de bóveda en C06.

## Encargo directo del usuario, enviado en la aplicación
2026-12-11: Codex transmitió estas correcciones en la sesión existente EYRAX Password Studio de Claude Code; mensaje visible como enviado. Resolver API 26 con evidencia, separar URI original/recreación/rotación/Home, conservar FLAG_SECURE y comprobaciones estrictas, mismo proyecto y cuota existente. Registrar recepción y resultados en claude.md. Codex continúa con C07 en storage_tests.rs y documentación; no tocar esos archivos. No se inicia otra sesión ni se cambia el plan de uso.
