# Empaquetador Tauri: ejecución completa verificada

El 22 de noviembre de 2026 se ejecutó de principio a fin `apps/tauri/build-windows.ps1 -ExperimentalGnu`, usando la caché separada `work/target-tauri-package`. La compilación terminó en **3 min 52 s**, sin avisos ni errores. El script comprobó el manifiesto mediante el nuevo verificador y creó el ZIP solicitado.

```powershell
$w = (Resolve-Path work).Path
& ./outputs/EYRAX/apps/tauri/build-windows.ps1 -WorkDirectory $w -Archive "$w/dependency-audit/tauri-packager-reproduction.zip" -ExperimentalGnu
```

La ejecución usó Rust 1.99.1, destino `x86_64-pc-windows-gnu` y GCC 16.2.0 de la carpeta `work`. Cargo/Rustup, PATH y temporales se configuraron para esas herramientas locales. El archivo de bloqueo no cambió; conserva `url` 2.5.9 y la corrección documentada en [la revisión de dependencias](verificacion-dependencias-2026-11-22.md).

## Comprobaciones observadas

- Un solo manifiesto de aplicación, ID 1.
- Ejecución `asInvoker`, `uiAccess=false`, Common Controls 6.0.0.0 y rutas largas.
- Windows creó y liberó correctamente el contexto de activación del ejecutable; esta comprobación no ejecuta la aplicación.
- El ZIP contiene exactamente `EYRAX-Tauri.exe`, `WebView2Loader.dll` y `README.md`.
- Se leyó cada entrada comprimida y su SHA-256 coincidió con el archivo compilado/preparado correspondiente.
- Se cotejaron nuevamente los proyectos/bloqueos .NET y el cambio acotado del bloqueo Tauri. El bloqueo del workspace Rust permanece sin cambios.

ZIP de reproducción, dentro de `work`: SHA-256 `953D9FA3C1CD8E98C2453EAEDA01B52E01BA9BAC8E5F9AFD3656057386B45D4B`.

Ejecutable de esa compilación: `9C30921E56B24E0E7B33A88FDA245A70E59F3A9DA443DD4228677B11B6F275D2`. Loader: `86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5`.

## Evidencia y límites

Los resultados están en `work/dependency-audit/tauri-packager-reproduction.log`, `tauri-packager-reproduction-verified.json` y `packager-inputs-verified.log`. Las rutas son relativas a la carpeta principal de trabajo.

Esto verifica el flujo real del script, no una simulación de Cargo. No se afirma reproducibilidad binaria bit a bit: el ejecutable generado en esta caché tiene otro hash que el de la primera entrega, y cada ZIP se contrastó contra su propio binario de origen. No se repitió el arranque de este segundo ejecutable ni las 20 pruebas de Tauri; la prueba de arranque aislada y esas pruebas pertenecen al ejecutable/estado de código verificados en el informe anterior.

El ZIP de seguridad entregado anteriormente se conserva intacto: SHA-256 `C01BFE13B222C676AAE45798AD3972E04B3CCF32ACBBBADB69B17B1778E492A2`. Su informe incluido documenta el estado de aquella entrega; este documento añade la comprobación posterior del empaquetador completo. No se sustituyó el archivo descargable ni su huella digital.

Solo se ejecutó la rama GNU experimental. La rama MSVC, distribución firmada, compatibilidad con otros equipos y revisión criptográfica externa siguen pendientes. Tampoco constituye una aprobación de la beta completa.
