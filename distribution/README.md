# Inventario previo a publicación

`prepare_inventory.py` coteja los bytes de los paquetes locales contra un recibo de hashes previamente verificados. No descarga, sube, ejecuta ni instala archivos. No usa credenciales y no verifica firmas criptográficas o versiones incrustadas en un binario: la versión procede del recibo y debe haberse comprobado en el empaquetado.

Desde esta carpeta, con Python 3.12:

```text
python -m unittest discover -s . -p test_prepare_inventory.py
python prepare_inventory.py --receipt receipts/beta-2026-12-06.json --directory CARPETA-DE-PAQUETES --output INVENTARIO-NUEVO.json
```

El recibo admite únicamente `project` y `artifacts`; cada paquete requiere `file`, `platform`, `version` y `sha256`. Se admiten Android `.apk` y Windows x86_64 `.zip`, uno por plataforma. Los nombres deben ser simples, sin carpetas o flujos alternativos; cada archivo debe ser regular, no un enlace simbólico, y medir entre 1 byte y 512 MiB. Las versiones usan tres componentes numéricos sin ceros iniciales y un prerelease opcional; el perfil no admite metadatos `+build`.

La salida contiene tamaños y hashes, sin rutas locales. Siempre es un inventario **manual**: `automatic_installation=false` y `signature_verified=false`. Este último valor expresa que esta herramienta no verificó firmas; no invalida las comprobaciones APK realizadas por separado. No es el manifiesto del actualizador Tauri ni una autorización para ejecutar un binario. Un hash coincidente no prueba quién publicó el archivo.

La salida debe ser nueva: un destino existente se conserva y provoca error. El inventario no bloquea los paquetes después del cálculo; el futuro publicador debe volver a cotejarlos al transferirlos. No sustituye la firma, autenticación del canal, procedencia del código o pruebas de instalación del [ADR 0005](../docs/adr/0005-gitlab-actualizaciones.md).
