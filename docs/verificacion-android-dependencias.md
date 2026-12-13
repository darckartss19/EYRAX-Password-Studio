# Dependencias Android: revisión del 22 de noviembre de 2026

OSV-Scanner 2.7.1 terminó con código 0 y sin avisos de vulnerabilidades conocidas para las coordenadas Maven de los dos archivos de bloqueo Android. Se cotejó cada paquete extraído con cada nombre y versión de los archivos originales, no solo el código de salida del escáner.

| Archivo | Paquetes extraídos y cotejados | SHA-256 del bloqueo |
| --- | --- | --- |
| `apps/android/app/gradle.lockfile` | 65 | `7da90028c2da8ac280b4428223b32a350149dc74b90ff4b88b918d8f6c089b3b` |
| `apps/android/core/gradle.lockfile` | 20 | `1d609fc541e425085fb972e8324f6ac360e8f78fdfa697719423b6d164a74feb` |

Hay **67 coordenadas únicas** entre ambos archivos. Los 85 registros no representan 85 paquetes diferentes. Incluyen dependencias de ejecución, pruebas y compilador presentes en esas configuraciones fijadas.

## Procedencia y ejecución

Se utilizó el ejecutable Windows x64 de la [publicación oficial v2.7.1](https://github.com/google/osv-scanner/releases/tag/v2.7.1), con SHA-256 `7121dcf420aefbbf89a7f0050c4d3094e079ff93afd334dfc96f16b02ec85800`, contrastado con el digest de la publicación. No se ejecutó un instalador ni se instaló globalmente. No se verificó de forma independiente su atestación SLSA; la comprobación realizada fue la del hash publicado por GitHub.

El proyecto documenta soporte de [archivos Gradle de bloqueo](https://google.github.io/osv-scanner/supported-languages-and-lockfiles/) y [selección explícita de archivos](https://google.github.io/osv-scanner/usage/scan-source/). Se copiaron únicamente los dos bloqueos a `work/dependency-audit/android/app` y `core`; se verificaron sus hashes contra los originales. El escáner recibió esos dos archivos y una configuración sin excepciones, sin recibir un APK, una bóveda ni credenciales.

Desde la carpeta de esas copias se ejecutó:

```text
osv-scanner scan source --lockfile app/gradle.lockfile --lockfile core/gradle.lockfile --all-packages --format json --output-file android-packages.json --config osv-scanner.toml
```

El registro informa de dos archivos/inodos analizados y cero directorios recorridos, con 65 y 20 paquetes respectivamente. La opción `--all-packages` conserva en el JSON los paquetes sin hallazgos para poder contrastar la cobertura de extracción.

## Evidencia

Las rutas siguientes son relativas a la carpeta de trabajo principal:

- `work/dependency-audit/osv-tool-provenance.json`: origen y hash del ejecutable portátil.
- `work/dependency-audit/android-input-hashes.json`: originales y copias cotejados.
- `work/dependency-audit/android/scanner-exit.json`, `scanner.stderr.log` y `android-packages.json`: ejecución y resultado completo.
- `work/dependency-audit/verify-android-osv.py`: exige coincidencia exacta de coordenadas, ausencia de hallazgos y conservación de los originales.
- `work/dependency-audit/android-osv-verified.json`: resumen de la comprobación independiente del resultado.

## Límites

No encontrar avisos conocidos no demuestra que cada paquete esté cubierto íntegramente por la base OSV ni que carezca de vulnerabilidades desconocidas. Se revisaron las versiones fijadas en esos dos archivos, no todos los posibles árboles de Gradle ni configuraciones no incluidas en ellos.

No se revisaron aquí SDK, NDK, distribución Gradle, plugins que no aparezcan en esos bloqueos, binarios del APK, código JavaScript, extensión ni seguridad operativa del teléfono. No se ejecutaron de nuevo pruebas de interfaz ni se realizó una auditoría del cifrado. El APK 0.1.10 y el código de producto permanecen sin cambios en esta comprobación. La revisión Rust/NuGet y sus avisos pendientes están en [el informe de dependencias del escritorio y servicio](verificacion-dependencias-2026-11-22.md).
