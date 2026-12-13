# Instalación y retirada del conector — 21 de noviembre de 2026

## Entrega

`extensions/browser/manage-host.ps1` permite registrar el host preparado para el usuario actual y retirarlo conservando los archivos. Verifica esquema del manifiesto, origen exacto, ejecutable vecino y SHA256 indicado. Rechaza registros existentes en HKCU/HKLM y guarda un recibo. La retirada comprueba que no haya valores adicionales, subclaves o un manifiesto distinto. Admite repetir una retirada y reinstalar tras una retirada correcta. Un recibo `preparing` permite retirar una asignación interrumpida, siempre que el registro siga vacío o corresponda al manifiesto esperado.

No se modifican políticas de ejecución ni HKLM. Mantener el manifiesto, ejecutable y recibo en su ubicación mientras el host esté registrado. El recibo es evidencia operativa local, no una firma ni una protección frente a otros procesos del mismo usuario. No se garantiza atomicidad frente a escrituras concurrentes de otros procesos.

## Pruebas efectivamente realizadas

- `test_manage_host.ps1`: registro Windows real, con clave ausente antes de comenzar. PASS: huella incorrecta rechazada, instalación activa, duplicado rechazado, valor extra preservado durante una retirada rechazada, retirada, retirada repetida y reinstalación. Registro: `work/manage-host-test.log`.
- `test_opera_native_safety.py`: cuatro pruebas con registro simulado, PASS. Registro: `work/opera-native-safety-current.log`.
- `test_opera_native.py --use-install-script`: PASS con Opera GX instalado, perfil nuevo, APIs reales y este instalador. El navegador detectó el host mientras estaba instalado y dejó de detectarlo después de retirarlo. Sin apertura de bóveda. Registro: `work/opera-managed-host.log`.
- Evidencia del último navegador: `work/opera-native-266e1d47-9170-47e0-b238-fdf1a7f94807/`, con imagen y recibo de retirada.
- Comprobación posterior independiente: clave exacta ausente en HKCU/HKLM, vistas 32/64.
- Graphify actualizado sin proveedor externo: 1553 nodos, 3100 relaciones, 86 comunidades.

Las rutas `work/` son relativas a la carpeta principal de trabajo.

## Compatibilidad y límites

El primer intento desde `powershell.exe` fue rechazado por la política de ejecución antes de registrar nada. La prueba pasó con PowerShell 7 (`pwsh`) disponible en este entorno; no se cambió la política para habilitar Windows PowerShell. Para reproducir esta integración se requiere PowerShell 7 y ejecución de scripts permitida por el entorno.

Esta entrega añade scripts de preparación para la beta; no constituye un instalador gráfico firmado. Opera se ejecutó sin ventana visible en un perfil aislado. El autorrelleno completo ya tiene evidencia separada en `verificacion-opera-gx-autorrelleno.md`; esta prueba concreta verifica instalación y diagnóstico nativo, no aprobación manual en Tauri. Los ZIP anteriores no se regeneraron y la beta completa sigue pendiente.
