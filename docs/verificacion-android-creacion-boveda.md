# Android: creación de bóvedas y frase maestra · 6 de diciembre de 2026

## Cambio

La interfaz Android comprueba la longitud UTF-8 antes de crear, abrir o reanudar. Una frase corta muestra un error junto al campo y devuelve el foco, sin enviar la operación al motor. Se conservan los límites de Rust: de 16 a 1024 bytes, no caracteres. Las copias temporales del array de clave se limpian al rechazar la entrada. La validación del motor sigue siendo obligatoria y no se ha debilitado.

| Antes | Después | Motivo |
|---|---|---|
| Frase corta enviada al motor con error genérico | Error junto al campo antes de crear | Explicar por qué no aparece un archivo |
| Ubicación privada poco explicada | Ayuda indica archivo privado y exportación de respaldo | Distinguir una bóveda interna de un archivo exportado |

Android utiliza el directorio privado `noBackupFilesDir`; crear una bóveda no exporta automáticamente un documento a Descargas. La exportación de respaldo cifrado utiliza el selector de documentos. No se cambió el formato cifrado ni se habilitaron permisos de Internet o respaldo automático.

## Evidencia disponible

- Prueba inicial del nuevo validador: compilación fallida por símbolos aún no implementados, conservada en `work/android-master-red.log`.
- Kotlin: 14 pruebas aprobadas, cero fallos y omisiones: 7 contra Rust real, 2 de búsqueda, 2 de vencimiento TOTP y 3 de longitud/UTF-8. Registro `work/android-master-green.log`; repetidas por el empaquetador final.
- Empaquetador completo: bibliotecas Android arm64-v8a y x86_64, generación de enlaces, aplicación, APK de pruebas, lint y pruebas Kotlin. `work/android-master-apk-build-retry.log`: compilación correcta en 3 min 39 s. Lint: ningún problema encontrado.
- APK 0.1.11-local, versión interna 12, mínimo API 26 y destino API 36. Firma v2 verificada. Sin permiso de Internet. SHA-256 `431184E32ACA9988A9BECBA965C7CD8269F73B2CE3C0EC26DAC6F985A08510B9`.
- El APK instalado en el emulador aislado se extrajo y su hash coincide con el entregado. Evidencia: `work/android-master-apk-verified.json`.

El primer intento de empaquetado chocó con la biblioteca Windows cargada por otra prueba simultánea. Se conservaron los registros y se repitió secuencialmente con éxito; no se modificaron permisos del archivo.

La primera suite gráfica pasó tres casos. El caso de creación verificó el aviso de frase corta, foco y ausencia de archivo, y después falló esperando el callback de cierre del teclado. El auxiliar ahora solicita ocultarlo y espera su visibilidad real mediante insets, sin ignorar el fallo ni omitir controles. Android documenta que el [ResultReceiver no determina de forma fiable la visibilidad del teclado](https://developer.android.com/reference/android/view/inputmethod/InputMethodManager). Los registros fallidos se conservan en `work/android-master-emulator-flow.log`.

## Verificación gráfica final

**4/4 aprobadas en Android 16 / API 36 / x86_64**, 131,136 segundos. Registro final `work/android-master-emulator-final-flow.log`; ejecución e instalación en `work/android-master-emulator-final-runner.log`. Se conservaron los logs fallidos por separado. El APK principal no cambió al corregir el auxiliar de teclado del APK de pruebas.

El caso ampliado comprueba error junto al campo, foco y ausencia del archivo con una frase corta. Después continúa el recorrido existente de nombre inválido, creación válida, aprobación de cambios, guardado, reapertura, protección al ir a segundo plano y recuperación cifrada. Los otros tres casos cubren documentos, auditoría y TOTP con un HMAC independiente. Son pruebas instrumentadas sobre interfaz nativa y motor real, no una prueba en teléfono físico ni una revisión manual con capturas.

Graphify se actualizó localmente en modo solo código y sin backend IA: **2427 nodos, 5280 relaciones y 139 comunidades**. Registro `work/android-master-graphify-final.log`. La herramienta avisó que su paquete local es más antiguo que la guía instalada; terminó correctamente y no se actualizó durante este hito.

El 6 de diciembre se repitió la versión **0.1.11 en Android 8 / API 26 / x86_64: 4/4 aprobadas**, en 124,327 segundos. Registro `work/android-master-api26-flow.log`; ejecución `work/android-master-api26-runner.log`. Ambos paquetes instalados se extrajeron y cotejaron: aplicación SHA-256 `431184E32ACA9988A9BECBA965C7CD8269F73B2CE3C0EC26DAC6F985A08510B9` y pruebas `99367FEEEB927D11B83329829A065F554C26B147C3144400CB3D7FA1846D7E1A`. Son los mismos paquetes finales usados en API 36. Las ocho ejecuciones finales en ambas plataformas pasaron; los intentos fallidos anteriores no se cuentan como aprobados.

La copia para el teléfono está en [Google Drive del usuario](https://drive.google.com/file/d/13srEAH1WwIz118mOpLo760l_zXjGNcZP/view?usp=drivesdk), con acceso de propietario y hash verificado mediante metadatos de Drive. No se habilitó un enlace público. Detalles locales: `work/android-master-api26-packages.json`.

## Alcance

APK de desarrollo, solo datos ficticios. No se probó un teléfono físico. La validación visible de la nueva frase al restaurar respaldos aún conserva su flujo anterior; esta entrega cubre crear, abrir y reanudar. El parser de importación TOTP del escritorio no añade un lector QR a Android. No se certifica la beta completa ni una auditoría criptográfica independiente.
