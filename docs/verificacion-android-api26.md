# Android 8: verificación del mínimo declarado

Resultado final del 22 de noviembre de 2026: **PASS en Android 8 y Android 16**, con el mismo APK principal y el mismo APK de pruebas final. Cuatro casos definidos, ejecutados una vez con éxito en cada plataforma: ocho ejecuciones aprobadas. Los reintentos fallidos se conservan por separado.

| Plataforma real | Suite final | Tiempo | Evidencia en `work` |
| --- | --- | --- | --- |
| Android 8.0.0 / API 26 / x86_64 | 4/4 PASS | 161,408 s | `android-api26-input-sync-flow.log`, `android-api26-input-sync-verified.json` |
| Android 16 / API 36 / x86_64 | 4/4 PASS | 218,371 s | `android-api36-input-sync-flow.log`, `android-api36-input-sync-verified.json` |

Los dos APK instalados se extrajeron y coincidieron con el entregado. APK de pruebas final: SHA-256 `9EF6BC90000727AAD51EF8FADF00800D37E502E68448A65537A1CF9C9F48080A`. El cierre de ambos dispositivos y servidores ADB aislados consta en `android-api26-input-sync-cleanup.json` y `android-api36-input-sync-cleanup.json`. No quedan procesos de estos dispositivos como parte de esta entrega.

La comprobación cruzada final (`work/android-compatibility-final-summary.json`) volvió a leer los dos registros completos, contó exactamente cuatro casos aprobados en cada uno, rechazó cualquier resumen FAILURES, comparó los SHA del APK principal y del controlador y comprobó que no seguían activos los emuladores propios ni escuchaban sus puertos ADB. El mapa final local contiene 2352 nodos, 5171 relaciones y 127 comunidades (`work/graphify-android-input-sync.log`).

## Alcance

Se comprueba el APK 0.1.10 existente, sin cambiar el mínimo de Android ni compilar otro APK principal. SHA-256: `41B28326F718CD684A98905AEE71F42B6BCDE77A8F45531366B690E7F3DD2E9F`. El objetivo es ejecutar los mismos cuatro recorridos de interfaz en Android 8.0.0/API 26 y volver a comprobar el controlador de pruebas ajustado en Android 16/API 36.

La imagen oficial instalada es `system-images/android-26/default/x86_64`, revisión 1. El dispositivo nuevo vive en `work/android-toolchain/avds/eyrax-local-8fbfd0bd810a.avd`; no se modificaron perfiles personales ni el emulador anterior. Se usan semillas públicas y datos ficticios. La instalación y creación constan en `work/android-api26-image-install.log`, `work/android-api26-avd-create.log` y `work/android-api26-avd.json`. La versión efectiva, ABI y nombre están en `work/android-api26-runtime.json`.

Se consultó la documentación oficial de [SDK Manager](https://developer.android.com/tools/sdkmanager) y [AVD Manager](https://developer.android.com/tools/avdmanager). El gestor instalado ofrece la nueva CLI para instalar el paquete con revisión fijada; se utilizó el comando AVD documentado que permite elegir expresamente la imagen antigua y la ruta local.

## Ajustes del controlador de pruebas

Android 8 no publica `ro.boot.qemu.avd_name` en esta imagen. Sí publica `ro.kernel.qemu.avd_name`, que coincide con el nombre previsto y el protocolo de consola del emulador. El helper consulta esa propiedad antigua solo si falta la moderna, conservando la exigencia de nombre exacto EYRAX, serial de emulador, arranque completo y ADB aislado fuera del puerto 5037. El parámetro opcional de nombre de registro permite guardar pruebas de cada plataforma en un archivo distinto; acepta únicamente un nombre simple terminado en `.log` dentro de `work`.

El primer intento pasó historial, TOTP y auditoría; el recorrido de recuperación falló al pedir a `ActivityScenario` volver a RESUMED después de un retorno desde Home (`work/android-api26-flow-initial.log`). La interfaz ya había permitido reautenticar, revisar la propuesta, confirmar y guardar. Se inspeccionó el invocador instalado de AndroidX (`work/android-api26-scenario-bytecode.log`, `work/android-api26-invoker-bytecode.log`).

La prueba mantiene el evento Home real y las comprobaciones de segundo plano. Ahora guarda la tarea original, la trae al frente y exige que se reanude la actividad que sigue el controlador; después conserva los ciclos de pausa/reanudación y las comprobaciones de privacidad y autenticación. No se quitan aserciones ni se sustituyen las pulsaciones por llamadas directas a botones. Cambió el APK de pruebas; el APK principal permanece idéntico.

| Antes | Después | Propósito |
| --- | --- | --- |
| Solo propiedad moderna del nombre del AVD | Alternativa antigua con la misma coincidencia exacta | Identificar el dispositivo propio en API 26 |
| Un único nombre de registro | Registro separado por ejecución/plataforma | Conservar evidencia sin confundir versiones |
| Retorno con un nuevo intento de Launcher | Retorno a la tarea original con aserción explícita de RESUMED | Mantener al controlador ligado a su actividad |

## Estado

El segundo intento volvió a pasar historial, TOTP y auditoría y avanzó hasta la cancelación del selector de documentos (`work/android-api26-flow-picker-failure.log`). En esta imagen, un solo evento Atrás dejó al selector del sistema en primer plano; la siguiente búsqueda de controles de EYRAX falló por ausencia de actividad reanudada. El controlador ahora envía hasta cuatro eventos Atrás reales, comprueba que la ventana pertenece al selector antes de actuar y exige volver a EYRAX. Mantiene las aserciones de cancelación, reautenticación e igualdad de los archivos privados.

La nueva compilación del APK de pruebas y Lint terminó correctamente en 55 segundos (`work/android-api26-picker-test-build.log`). El mapa local se actualizó sin servicios externos: 2352 nodos, 5171 relaciones y 127 comunidades (`work/graphify-android-api26.log`).

El tercer intento (`work/android-api26-confirmed-flow.log`) pasó tres de cuatro recorridos. El recorrido largo superó la cancelación, exportó y verificó el respaldo, pero falló al seleccionar ese archivo para restaurarlo: `ACTION_CLICK` no estaba disponible. La jerarquía real del selector (`work/android-api26-picker-window.xml`) muestra la fila y el título habilitados y visibles, sin ancestro con acción de clic. El controlador conserva la acción semántica cuando existe; si no existe, exige un nodo visible del selector y envía eventos táctiles reales al centro de sus límites. No selecciona una URI por código ni omite el descifrado, la autenticación o la comparación del resultado restaurado.

Android 8.0.0/API 26 tuvo además un PASS previo de cuatro recorridos en 168,467 segundos (`work/android-api26-touch-flow.log`), con el controlador anterior a la sincronización final de Atrás. Su compilación y Lint pasaron en 57 segundos (`work/android-api26-touch-test-build.log`). Se conservan el resumen (`work/android-api26-verified.json`) y el cierre de esa primera sesión (`work/android-api26-cleanup.json`). El resultado válido del controlador final es el de 161,408 segundos de la tabla inicial.

Android 16/API 36 pasó los cuatro recorridos con la sincronización final de Atrás, y después se repitió ese mismo controlador con éxito en Android 8. Los resúmenes y cierres finales figuran en la tabla inicial.

No se ha cambiado el código de la aplicación ni recompilado otro APK principal para esta comprobación.

En la repetición de API 36, el primer arranque mostró una ventana ANR de SystemUI y el helper rechazó iniciar la instalación. Se reinició solo el dispositivo propio y se comprobó un identificador de arranque diferente y foco en Launcher (`work/android-api36-compat-reboot.json`). La suite posterior pasó tres casos y falló en una pulsación del cuarto antes del retorno por Home: InputDispatcher rechazó un evento DOWN porque aún registraba un puntero presionado (`work/android-api36-compat-flow.log`, `work/android-api36-compat-input-logcat.log`). No se ocultó el fallo ni se cambió la pulsación por una llamada directa al botón. Se repite la suite con idéntico código y registros separados para distinguir un fallo intermitente de uno reproducible.

La repetición inmediata falló en los cuatro casos en 18,175 segundos (`work/android-api36-compat-repeat-flow.log`): el estado de entrada seguía bloqueado. El registro original muestra primero una pulsación rechazada por la capa del sistema `Dim Layer for - Task=143`, con `BLOCK_UNTRUSTED`, después de cerrar un diálogo con Atrás. A continuación aparecen los DOWN rechazados por un puntero aún presionado. Esto identifica un fallo de sincronización del controlador con las capas de ventana; no se desactiva la protección frente a ventanas superpuestas.

Se cambió solo el helper Atrás: ahora envía KEY_DOWN/KEY_UP reales mediante `UiAutomation.injectInputEvent(..., true)` y comprueba su recepción, en lugar de terminar el comando de shell y esperar únicamente a la cola de la actividad. La [implementación oficial de UiAutomationConnection](https://android.googlesource.com/platform/frameworks/base/+/HEAD/core/java/android/app/UiAutomationConnection.java) sincroniza las transacciones de ventana/entrada tras KEY_UP; la variante pública de UiAutomation solicita esperar las animaciones. Se reinició el dispositivo propio para limpiar el estado bloqueado (`work/android-api36-input-reset.json`). El cambio quedó verificado con las dos suites finales completas.

La compilación final de este ajuste y Lint terminaron en 1 min 20 s (`work/android-input-sync-test-build.log`). El APK principal siguió con el mismo SHA; el APK de pruebas cambió a `9EF6BC90000727AAD51EF8FADF00800D37E502E68448A65537A1CF9C9F48080A`. El segundo reinicio volvió a mostrar el aviso de SystemUI: se inspeccionó su jerarquía real (`work/android-api36-systemui-window.xml`), se seleccionó «Wait» y se confirmó foco en Launcher antes de iniciar la suite. No se cambiaron ajustes de seguridad ni se desactivaron las animaciones del sistema.

Los cuatro casos definidos son los mismos en ambas plataformas:

1. Cambio manual e historial con aprobación nuevamente desmarcada al volver a abrir.
2. Configuración, refresco, privacidad y retirada confirmada de TOTP.
3. Auditoría local sin escritura y navegación a una cuenta fuera del filtro actual.
4. Creación y guardado, propuesta aprobada, protección al pasar a segundo plano, papelera, fallos de proveedor, cancelación, exportación y restauración cifrada. La restauración rechaza una frase incorrecta sin crear el archivo, usa otra frase maestra al aceptar el respaldo, conserva el archivo original y permite reabrir la nueva copia con la contraseña esperada.

El controlador usa pulsaciones, selectores y archivos del dispositivo de prueba. El proveedor sintético fallido cubre conservación de los archivos privados; la exportación y apertura finales se realizan con el selector de documentos real. No se repiten en este hito las 38 pruebas Rust ni las 11 Kotlin del informe TOTP anterior, porque no se modificó el código de producto. Tampoco se suman los reintentos fallidos como recorridos aprobados.

No se sustituye un teléfono físico ARM64 ni se prueban todas las versiones intermedias/OEM. Verificar compatibilidad de ejecución con una imagen antigua no certifica la seguridad de ese sistema operativo ni autoriza usar contraseñas reales en la beta. Siguen pendientes QR, passkeys, funciones móviles restantes y revisión criptográfica externa.
