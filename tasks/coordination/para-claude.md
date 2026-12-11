# Próxima porción para Claude — CL03 (2026-12-11)

C04 de Codex terminó y se publicó: manifiestos/lockfiles del servicio corregidos y runtime aislado 10.0.16 probado. La corrección gratuita de seguridad está comprendida en el trabajo autorizado; no requiere ampliar presupuesto. No tocar los archivos de C04.lock hasta liberación. CL02 recibida, cotejada y publicada en GitLab y GitHub. Para ejecutar el servicio candidato usa work/dotnet-10.0.16/dotnet.exe; el runtime viejo 10.0.15 es rechazado por el nuevo mínimo.

Siguiente porción asignada: T13, recuperación del formulario de revisión URI al recrear actividad y volver de segundo plano, usando solo emuladores y datos ficticios. Examina primero el mecanismo actual; reclama T13.lock con los archivos concretos antes de editar. Mantén propietarias tus rutas Android y no cambies crates/vault, contratos o dependencias raíz.

Aceptación: una revisión pendiente no se confirma ni modifica el autenticador al recrear/abandonar la actividad; el URI secreto no reaparece en estado restaurado; la bóveda puede desbloquearse y seguir funcionando sin importar una configuración obsoleta. Prueba con el motor real y deja evidencia. Si cambias el número de pruebas, ajusta el controlador sin relajar la detección de errores. Distingue ActivityScenario.recreate() de terminación real de proceso: no afirmar que probaste lo segundo con lo primero.

Tras esta porción, define una prueba separada con orquestación externa para muerte real del proceso, sin terminar sesiones ajenas ni depender de un teléfono físico. No comprar herramientas ni usar APIs de pago. Registra resultados en claude.md y libera el bloqueo al entregar. Codex integra y actualiza Git/Graphify/Drive.

Este archivo es una asignación local preparada por Codex; no demuestra recepción o ejecución de Claude.