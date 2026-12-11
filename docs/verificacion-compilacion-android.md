# Compilación del núcleo Kotlin y Android — 21 de noviembre de 2026

## Resultado

El módulo `apps/android/core` compila los enlaces Kotlin y pasó **dos pruebas contra la biblioteca Rust real mediante JNA**, ejecutadas en JVM Windows. Además, el mismo núcleo se compiló como bibliotecas Android release ARM64 y x86_64. No hay todavía una aplicación Android ni un APK, y estas pruebas no acreditan ejecución en ART/emulador/teléfono.

## Herramientas y archivos entregados

Se prepararon herramientas locales en `work/android-toolchain`: Temurin JDK 21.0.13.1+2, Gradle 8.13, Android CLI 1.1.16919734, plataforma Android 36, Build Tools 36.0.0, Platform Tools y NDK 28.2.13676358. Se instalaron los targets Rust `aarch64-linux-android` y `x86_64-linux-android` en el toolchain de work. No se usaron instaladores del sistema ni se modificó PATH global.

El ZIP JDK se comprobó con SHA256 publicado en la API de Adoptium; Gradle se comprobó con SHA256 publicado por Gradle. El archivo de herramientas de Google se comprobó con tamaño y SHA-1 publicados en su repositorio HTTPS. Se conservaron fuentes y metadatos en `work/android-toolchain/jdk-source.json`, `gradle-8.13.sha256`, `sdk-tools-source.json` y `sdk-repository.xml`. Las operaciones posteriores de instalación de paquetes se ejecutaron con `--no-metrics`; no se instaló el paquete de habilidades sugerido por la herramienta externa.

Fuentes nuevas del proyecto: settings/build Gradle Kotlin DSL, módulo `core`, bloqueo estricto `core/gradle.lockfile`, wrapper Gradle con checksum, dos pruebas Kotlin y scripts `test-core-windows.ps1` y `build-native-windows.ps1`. El módulo usa Kotlin 2.2.21 y JNA 5.17.0; compila con JDK 21 a bytecode Java 17, comprobado con javap (major 61). La aplicación Android futura deberá aportar el AAR de JNA; la prueba JVM aporta su JAR y la biblioteca Rust Windows.

## Pruebas y evidencia

- Primera compilación Kotlin/JVM y dos pruebas correctas: `work/android-kotlin-tests.log`.
- Compilación Java 17 y wrapper generado: `work/android-jvm17-tests.log`.
- Ejecución mediante el script entregado y wrapper real: PASS, `work/android-core-script-tests.log`. Fuerza ejecutar las pruebas y comprueba exactamente dos resultados, cero errores/fallos/omisiones. La DLL nativa está declarada como entrada de Gradle para evitar ignorar cambios del motor.
- JUnit XML: `work/android-gradle-build/core/test-results/test/TEST-studio.eyrax.core.NativeVaultTest.xml`. Comprueba Unicode real, cifrado, metadatos sin contraseña, aprobación/descarte, archivo no sobrescrito, clave incorrecta, rutas, suspensión y reanudación con cambios pendientes.
- Bytecode: `work/android-jvm-bytecode.log`.
- Build Android inicial: `work/android-native-build.log`. Repetición y comprobaciones incorporadas al script: `work/android-native-repro.log`.
- Inspección ELF, símbolos y alineación de segmentos LOAD de al menos 16 KB: `work/android-elf-arm64-v8a.log`, `work/android-elf-x86_64.log`, `work/android-native-verification.json`.
- Los enlaces Kotlin generados desde **cada `.so` Android** tienen el mismo SHA256 que los generados desde la DLL Windows: `60F997159116591284D9F83C3BC168FF846BECFFC823E949DC05C72F2B5C6030`. Resultado registrado en `work/android-contract-verification.json`. Es una comparación de contratos generados, no una prueba de carga en Android.
- Sintaxis de los scripts PowerShell revisada y mapa Graphify actualizado localmente: 1954 nodos, 4073 relaciones, 120 comunidades.

Las rutas `work/` son relativas a la carpeta principal de trabajo. Las primeras comprobaciones detectaron diferencias de formato de respuesta HTTP del checksum Gradle y nombres de paquetes en el sdkmanager obsoleto; se corrigieron antes de contar la preparación como verificada. La CLI actual utiliza nombres de paquetes con `/`.

## Componentes compilados

| Archivo relativo a work | Tamaño | SHA256 |
| --- | ---: | --- |
| `android-native-libs/arm64-v8a/libeyrax_mobile.so` | 1391944 bytes | `58C0CAB007AABBAFAE296B0C59ECBFF1C913897CEE79AE11CDFA8EF653852F43` |
| `android-native-libs/x86_64/libeyrax_mobile.so` | 1315616 bytes | `D2F257A97B9B4C68F899273EDE2DD5892909CD3F70E5B505F3CD51786C40FDFC` |

El módulo JVM produce también `work/android-gradle-build/core/libs/core.jar`. Estos archivos son componentes intermedios, no instaladores ni aplicaciones para abrir en Windows o Android. Las bibliotecas usan API nativa 26 y están preparadas para empaquetarse en un futuro cliente con los mismos enlaces UniFFI.

## Pendientes

Crear la aplicación Kotlin y su interfaz, conectar ciclo de vida/temporizador y limpieza de vistas, empaquetar JNA y las bibliotecas por ABI, producir APK, probar en emulador y teléfono y completar los demás flujos móviles. Compilar y alinear para 16 KB no acredita por sí solo compatibilidad de todo el APK. No se ejecutó una auditoría completa de dependencias ni se midió cobertura Kotlin. La beta general sigue activa y solo se usaron datos ficticios.
