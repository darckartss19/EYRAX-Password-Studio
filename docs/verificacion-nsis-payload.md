# Verificador de carga útil NSIS — 2026-12-11

Avance C02 de T29. El empaquetador registra por separado el hash del ejecutable de referencia y el hash esperado de la carga útil NSIS. El marcador Tauri UNK se transforma a NSS solo en memoria; cualquier otro byte distinto en el ejecutable instalado provoca rechazo. No se reescribe el archivo de referencia ni el instalado.

## Corrección nueva
El controlador Python componía un comando PowerShell con rutas interpoladas entre apóstrofos. Una ruta con un apóstrofo rompía la invocación. Antes del cambio, la prueba nueva test_handles_literal_paths_with_shell_metacharacters falló (returncode 1). Ahora usa un script fijo de pruebas, check-nsis-payload.ps1, invocado mediante -File y argumentos separados. Las rutas de referencia e instalación con apóstrofos, punto y coma y sintaxis $() se tratan como datos. El wrapper conserva los errores terminantes. Los casos negativos comprueban mensaje y código de salida distinto de cero.

## Verificación de esta sesión
- Seis casos del verificador: ruta literal, transformación esperada sin escritura, referencia ya tipada, otro byte alterado, marcador ausente y duplicado: OK.
- Seis casos del empaquetador: versión canónica, destino existente, clave privada dentro del repositorio, directorio como clave, tamaño y formato público: OK. Estas pruebas rechazan antes de compilar o usar una clave real.
- Análisis sintáctico PowerShell de wrapper, verificador y builder: sin errores.
- Revisión de alcance: no se añadieron dependencias, opciones de producto ni cambios de cifrado. Solo datos sintéticos. La invocación no usa -Command ni una cadena construida con rutas.

Reproducir desde la carpeta de sesión con Python y pwsh disponibles:

```powershell
$env:EYRAX_TEST_WORK = Join-Path (Get-Location) 'work'
python -m unittest discover -s outputs/EYRAX/apps/tauri/tests -p test_nsis_payload.py -v
python -m unittest discover -s outputs/EYRAX/apps/tauri/tests -p test_installer_script.py -v
```

Registros de esta ejecución en work/nsis-path-regression-2026-12-11.log y work/installer-input-checks-2026-12-11.log, fuera del repositorio. Los seis casos del empaquetador no constituyen una compilación nueva del instalador. La compilación y firma de los paquetes A/B corresponde a la evidencia anterior.

## Mapa y coordinación
Graphify se ejecutó localmente con --code-only y GRAPHIFY_BACKEND=none: 2596 nodos, 5693 aristas y 150 comunidades. [Versión final v3 en Drive privado](https://drive.google.com/drive/folders/1JCltE_I8pYc27KFMiS6M_eJB62LyRU8m): grafo, HTML, informe, límites y manifiesto; cinco archivos verificados por tamaño y SHA-256, sin compartición pública. Las versiones anteriores se conservaron. El extractor SQL sigue incompleto por dependencia ausente y hay diferencia entre guía y paquete; no se atribuye cobertura semántica completa.

La instantánea incluye la carpeta compartida durante T13 de Claude y puede reflejar código móvil todavía en preparación. No acredita sus pruebas. Se revisaron periódicamente su registro y bloqueo, sin editarlos: siguen asignados MainActivity, strings, escenario instrumentado, versión de APK, runner de emulador y enlaces regenerados. Sin nueva entrega verificada en ese registro al cerrar C02. No se publican esos cambios móviles en este incremento.

## Sigue pendiente
Ensayo instalado A → B → desinstalación, preservación de bóveda tras cada paso, accesos directos y canal de producción. No se cerró ninguna ventana ni se actualizó o desinstaló una aplicación en esta sesión. T29 sigue abierta. El probe Rust local del ensayo permanece fuera de este cambio de código; sus resultados de lectura se documentaron en C01.