# Historial cifrado de contraseñas

Paquete Windows x64: `EYRAX-beta-historial-r3-windows-x64.zip`.
SHA-256: `6A4A9DC9D86D1FC4829E19CABA912A9D8E85143AF92D7AF3047CD29545CAB88F`.

## Comportamiento

Cada cambio confirmado guarda la contraseña sustituida junto con la revisión de sustitución. Se conservan las últimas 20 contraseñas anteriores por entrada; al superar el límite se retira la más antigua de la revisión abierta. La colección se cifra junto con la entrada y se incluye en respaldo, sincronización y papelera. Los archivos compartidos contienen únicamente título, usuario, URL y contraseña vigente.

Recuperar una contraseña histórica produce una propuesta asociada a la sesión y revisión actuales. Cancelarla no cambia la contraseña ni la revisión. Confirmarla pasa la contraseña vigente al historial. La consola privada incorpora `historial ID` y `proponer-historial ID`. La lista de revisiones no muestra contraseñas.

| Antes | Después | Motivo |
| --- | --- | --- |
| Sin consulta de contraseñas anteriores | Historial con selección explícita y vista previa oculta | Permitir recuperación controlada |
| Sin aprobación de recuperación histórica | Continuar y confirmación manual, con Cancelar como acción predeterminada | Mantener la aprobación del propietario |
| Las acciones podían ocupar más filas que el panel | Panel de acciones desplazable | Mantener accesibles los nuevos controles |

Se valida el límite, orden, revisión y tamaño de cada versión histórica al abrir datos locales o recibidos. La confirmación comprueba el tamaño serializado final contra el límite del formato de 1 MiB. Si excede ese límite, revierte contraseña, historial y revisión en memoria. No cambia el algoritmo de cifrado ni añade dependencias.

## Verificación ejecutada

- Prueba escrita antes de implementar: falló porque no existían `password_history` ni `propose_history`.
- `cargo fmt` y `cargo clippy --locked --all-targets --all-features -- -D warnings`: código 0.
- `cargo test --locked`: 40 pruebas pasadas, 0 fallidas, 1 ignorada que exige el arnés API/PostgreSQL.
- Casos nuevos: límite de 20, descarte, confirmación histórica, persistencia cifrada, conservación en papelera, respaldo y transferencia cifrada, exclusión de historia en compartición y rechazo por tamaño sin alterar estado.
- Compilación optimizada de los seis ejecutables Windows: código 0.
- Recorrido automatizado de formularios Windows sobre el ZIP final extraído: historial con selección explícita, contraseña oculta, cancelar y confirmar; más las regresiones de guardado, búsqueda, papelera, bloqueo, respaldo, importación, TOTP y auditoría.
- Graphify local actualizado sin LLM: 841 nodos, 1637 relaciones. SQL sigue sin símbolos por faltar `tree_sitter_sql`; el extractor tampoco modela símbolos del script PowerShell de pruebas.

## Límites

No se midió cobertura global ni se probó con dispositivos físicos o servidor de producción. La sincronización del historial se comprobó aplicando operaciones cifradas entre instancias locales del motor. No es un historial de modificaciones de título, usuario, URL o configuración TOTP. Las versiones antiguas retiradas pueden seguir en respaldos o archivos previos. Clientes anteriores sin soporte del campo histórico rechazan estos documentos. La beta mantiene pendientes Tauri, Android, extensión, passkeys y demás puntos de `estado-beta.md`. Utilizar datos ficticios.
