# Estado recuperado de EYRAX

Proyecto localizado y comprobado el 22 de noviembre de 2026. Se conserva el trabajo existente y se continúa en solitario.

- APK principal: `outputs/EYRAX-Android-local-v0.1.10-debug.apk` (ruta desde la carpeta de trabajo). SHA-256 comprobado: `41B28326F718CD684A98905AEE71F42B6BCDE77A8F45531366B690E7F3DD2E9F`.
- La compilación del controlador Android y Lint terminaron correctamente: `work/android-api26-picker-test-build.log`, `BUILD SUCCESSFUL in 55s`.
- El controlador final pasó cuatro recorridos en Android 8/API 26 (161,408 segundos) y cuatro en Android 16/API 36 (218,371 segundos). Los registros son `work/android-api26-input-sync-flow.log` y `work/android-api36-input-sync-flow.log`. Los resúmenes `android-api26-input-sync-verified.json` y `android-api36-input-sync-verified.json` verifican el mismo APK principal y el mismo APK de pruebas. Los cierres constan en sus respectivos archivos `input-sync-cleanup.json`.
- Se conservan los intentos fallidos: retorno a la actividad, cancelación/selección del documento y sincronización de Atrás con capas del sistema. Los ajustes mantienen las comprobaciones de reautenticación y de los archivos cifrados. No se modificó el APK principal.
- El plan de esta comprobación y sus límites están en `verificacion-android-api26.md`; el alcance general pendiente sigue en `estado-beta.md`.

Esto recupera el estado del desarrollo. No restaura contraseñas personales ni declara terminada la beta. Se siguen utilizando exclusivamente datos ficticios.
