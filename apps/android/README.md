# Android Kotlin — aplicación local experimental

Hay una aplicación Android con interfaz nativa y motor cifrado Rust. El APK 0.1.10 local pasó cuatro recorridos gráficos con datos ficticios en un emulador Android 16 AOSP x86_64, incluyendo búsqueda por metadatos, navegación y edición de rutas de tres niveles, recuperación de propuestas y respaldo/restauración con el selector real de documentos. Consulta los [resultados y límites](../../docs/verificacion-android-totp.md). No se ha probado en un teléfono físico y la beta sigue incompleta.

Permite crear y abrir bóvedas en la carpeta privada de la aplicación, añadir entradas, revelar secretos ocultos, generar propuestas con tres referencias, aprobar o descartar y guardar en un archivo nuevo. La suspensión protege los cambios en memoria con cifrado y exige la frase para reanudar. La actividad y los diálogos protegen las capturas. No solicita permisos de Internet ni almacenamiento y excluye los archivos de las copias automáticas del sistema.

Una propuesta se conserva cifrada en memoria al salir de la aplicación. Para recuperarla se exige la frase maestra y una revisión con aprobación nueva; la contraseña vigente no cambia al reanudar. Cerrar el proceso pierde la propuesta. Usa únicamente datos ficticios mientras continúen las pruebas.

## Compilar y verificar

`build-local-apk-windows.ps1` genera los enlaces Kotlin, compila Rust para ARM64 y x86_64, construye el APK y las pruebas instrumentadas, ejecuta lint y las pruebas JVM, y verifica firma y alineación. Recibe WorkDirectory, JavaDirectory, AndroidSdk y Destination; el destino debe ser nuevo. Las herramientas y cachés locales quedan dentro de work.

`test-emulator-windows.ps1` instala y prueba exclusivamente la sesión de emulador local identificada por SessionFile. Requiere una sesión propia activa; el archivo histórico de la ejecución documentada corresponde a un emulador ya detenido.

El wrapper fija Gradle 8.13, Kotlin 2.2.21 y bytecode Java 17. Se usa JDK 21, SDK 36 y NDK 28.2.13676358. UniFFI 0.32.2 genera el contrato Kotlin desde Rust; no editar manualmente generated. JNA 5.19.1 se aporta como AAR en la aplicación y como JAR en las pruebas JVM. Las dependencias Gradle tienen bloqueo estricto.

`test-core-windows.ps1` comprueba siete pruebas JVM contra la biblioteca Rust real, dos de filtrado/navegación por metadatos y dos de vencimiento TOTP. `build-native-windows.ps1` verifica las bibliotecas Android, su arquitectura y alineación de 16 KB. Estas verificaciones complementan la prueba instrumentada y no sustituyen las pruebas en equipos físicos.

## Revisión de dependencias

La [revisión de dependencias Android](../../docs/verificacion-android-dependencias.md) cotejó los 65 paquetes de `app` y los 20 de `core` con OSV-Scanner, sin avisos conocidos devueltos. Hay 67 coordenadas únicas; el resultado no certifica el APK ni cubre SDK/NDK o configuraciones fuera de esos bloqueos.

## Pendiente

Siguen pendientes sincronización, compartición, QR, passkeys y autofill en Android. Historial y TOTP locales ya cuentan con implementación y pruebas documentadas más abajo. Faltan pruebas ARM64 físicas, accesibilidad y recuperación de cambios no guardados tras finalizar el proceso. El mismo controlador final pasó sus cuatro recorridos en Android 8 y en Android 16: [compatibilidad API 26/36](../../docs/verificacion-android-api26.md). Los informes anteriores de [puente](../../docs/verificacion-puente-movil.md) y [compilación](../../docs/verificacion-compilacion-android.md) conservan sus resultados históricos.

El respaldo explícito usa una frase de recuperación independiente. La copia externa se verifica tras escribir; restaurar exige una sesión cerrada y crea un archivo privado nuevo con otra frase maestra. Consulta el [contrato de recuperación](../../contracts/mobile-recovery.md). USB físico y proveedores de nube siguen pendientes.

La entrada seleccionada muestra categoría, grupo y subgrupo. Editar datos conserva la contraseña; mover cambia la ruta con validación del motor. Ambas acciones se rechazan si hay una propuesta pendiente. La navegación por tres niveles y la búsqueda por datos de cuenta ya están implementadas; los filtros se limpian al pausar o proteger.

La actividad usa AndroidX Activity 1.13.0 con dependencias bloqueadas. Atrás sube un nivel dentro de los grupos; en la raíz se delega al sistema. Los diálogos conservan su cierre propio y una propuesta cerrada sigue pendiente sin aprobación. AndroidX declara un permiso interno de firma para receptores privados; el APK no solicita Internet ni acceso general al almacenamiento.

La papelera permite retirar con confirmación, restaurar el registro completo y eliminar de la copia actual mediante casilla y botón explícitos. No modifica respaldos ni archivos anteriores. El resumen móvil incluye solo metadatos de identidad/ubicación de las entradas retiradas. Los selectores usan contratos AndroidX de documentos.

Si el documento no está disponible, la interfaz permite cambiar o descartar el destino del respaldo o el archivo elegido para restaurar. Cancelar el selector limpia esa selección. Estas acciones no borran documentos ni inician una transferencia. Un proveedor de pruebas que rechaza aperturas verificó la recuperación del flujo y la conservación exacta de archivos privados; no sustituye pruebas de USB o nube.

El cambio manual pide repetir la contraseña y prepara una propuesta. El historial muestra hasta 20 revisiones, sin contraseñas en la lista; elegir una prepara otra propuesta. Ambos métodos exigen revisión y confirmación manual. La confirmación vuelve a estar desmarcada tras cerrar el diálogo o reanudar. El puente rechaza nuevas propuestas, añadir, guardar y bloquear sin descarte explícito mientras haya una propuesta sin resolver. El helper del emulador exige ahora cuatro recorridos aprobados y rechaza una ventana del sistema bloqueada antes de ejecutar las pruebas.

Auditar contraseñas revisa longitud inferior a 15 caracteres y repetición exacta entre cuentas activas, sin devolver contraseñas ni modificar archivos. Elegir un resultado limpia búsqueda y ruta y selecciona la cuenta. No analiza historial ni papelera y no comprueba filtraciones. Los resultados se ocultan al proteger la sesión; una lista vacía no garantiza seguridad.

El autenticador TOTP permite configurar/reemplazar una semilla Base32 con SHA1/SHA256/SHA512, 6/8 dígitos y periodos 15/30/60. La confirmación se desmarca si cambia un dato. La consulta usa un campo oculto, cuenta atrás y refresco automático sin renovar la actividad. Pausar cierra y limpia el código. La retirada exige confirmación y no modifica el servicio externo ni los respaldos anteriores. El formulario no devuelve la semilla guardada. QR y passkeys siguen pendientes.
