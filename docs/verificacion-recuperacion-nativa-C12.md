# C12: restauración y reapertura en Tauri real

Fecha: 2026-12-13. Codex. Solo datos ficticios en carpeta aislada de `work/recovery-native-C12-*`. Sin IPC simulado, CDP, llamadas a comandos desde la consola del navegador ni bóvedas del usuario.

## Resultado observado

1. Compilado el cliente Tauri desde la fuente actual con `build-windows.ps1 -ExperimentalGnu`, Cargo `--locked`: salida 0, compilación 2 min 06 s. Manifiesto Windows comprobado: un recurso de manifiesto, asInvoker, UiAccess false y contexto de activación válido.
2. Creada una instantánea cifrada ficticia mediante el ejemplo existente `installer-vault-probe`, con una entrada, revisión 0 y frase pública de ensayo. Se usó como entrada de restauración; no fue una exportación desde la interfaz.
3. En la ventana real se abrió Restaurar respaldo y se introdujeron la frase de recuperación pública y una nueva frase ficticia distinta, repetida. Se recorrieron los selectores de Windows de origen y destino.
4. La aplicación terminó mostrando Revisión 0 / Archivo guardado y la cuenta `demo@example.invalid`, con sitio `https://example.invalid`.
5. Se bloqueó la sesión. Se introdujo la nueva frase maestra y se seleccionó el archivo guardado mediante Abrir bóveda. La ventana mostró Bóveda abierta con la ruta efectiva y la misma cuenta/grupo.
6. Se bloqueó otra vez y se cerró únicamente la instancia de ensayo. La lista de ventanas confirmó su cierre. Los dos archivos ficticios se conservaron.

El selector guardó el destino como `restaurada.eyrax` en la carpeta aislada, aunque se había intentado introducir `restored.eyrax`. El primer intento de reapertura con este último nombre mostró el aviso de archivo inexistente. Tras comprobar el directorio, se reabrió el nombre efectivo. No se atribuye ese cambio a un defecto de EYRAX: puede proceder del manejo del campo del selector durante la automatización. No hubo sustitución ni renombrado de archivos.

## Evidencia de archivos

El original y el restaurado tienen 401 bytes cada uno. El SHA-256 del original antes y después es `A6180160FA3BDF09118BC52EAF6FAF9575E3CC2009450F8D5141CEF6615870E4`. El destino tiene cifrado distinto y se reabrió con la nueva frase. Los hashes, rutas y estado final están en `work/C12-native-session.json`; la observación de accesibilidad y la identidad del ejecutable se conservan en el recibo C12.

Paquete local experimental: `outputs/EYRAX-Tauri-C12-2026-12-13-experimental.zip`, SHA-256 `20AAF9A0473BC0712B0A984D6DE3D3170E461C8E8D49C1CDA03E63E2EC465B75`. No es una versión publicada, un instalador MSVC ni una firma de producción.

## Alcance pendiente

Este recorrido acredita restauración positiva, apertura de la copia y preservación del original en esta compilación GNU/Windows/WebView2. Los casos de frase incorrecta, archivo alterado y destino existente se verificaron en el motor en [C11](verificacion-formulario-recuperacion-C11.md), **no en este recorrido nativo**. También faltan exportación y cancelaciones con los selectores reales, USB físico y otros equipos. T10 permanece abierto; la beta completa no se acepta por este resultado.

No cambió código de producción en C12. El mapa AST v9 sigue siendo el vigente; esta entrega añade evidencia de ejecución y no nuevas relaciones de código. No se añadieron dependencias, cuotas ni servicios pagados.
