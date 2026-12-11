# Verificación de fase 1 · 10 de noviembre de 2026

## Generador TOTP

Pasaron las 11 pruebas Rust y Clippy en Windows x64. TOTP coincidió con los 18 vectores del apéndice B para HMAC-SHA-1, SHA-256 y SHA-512. La prueba adicional verificó códigos de seis dígitos, cambio de periodo y rechazo de una semilla demasiado corta. También se ejecutó `totp-demo` con la semilla pública de ejemplo. Quedan pendientes el almacenamiento cifrado de semillas por entrada y la interfaz de autenticador. [RFC 6238](https://www.rfc-editor.org/rfc/rfc6238.html#appendix-B)

## Cifrado de recuperación

La prueba de integración también modificó un byte de una copia ficticia y trató de restaurarla con la frase correcta. El ejecutable rechazó la copia, no creó un destino y mantuvo la sesión abierta con sus dos entradas. Se recompiló la ventana con orden de tabulación explícito en el diálogo de recuperación. Falta comprobar ese orden directamente con el teclado.

La integración WinForms compiló en Windows x64. Una prueba automatizada invocó los métodos del ejecutable gráfico con una frase ficticia que contiene un acento, verificó que una frase errónea no producía archivo y volvió a abrir la restauración correcta con dos entradas. Queda pendiente probar los nuevos diálogos con clics.

Pasaron nueve pruebas del núcleo y Clippy. La prueba nueva verificó que la clave de origen no abre el respaldo, que la clave independiente conserva las entradas y la revisión, y que el destino existente se preserva. En Windows x64 se ejecutó el ciclo de terminal respaldar, restaurar y reabrir con dos entradas en revisión 1. USB físico y segundo equipo siguen pendientes.

## Auditoría desde la ventana · 13 de noviembre de 2026

**Pasó en Windows x64.** Abrí una instantánea ficticia con dos entradas que compartían una contraseña de ocho caracteres. Al pulsar **Auditar**, el diálogo marcó las entradas 0 y 1 como «contraseña corta y reutilizada». El diálogo mostró los motivos y los IDs. Al cerrarlo, el foco volvió a **Auditar** y la bóveda siguió en revisión 1. El SHA-256 del archivo se mantuvo idéntico.

## Interfaz gráfica y primer incremento de fase 2 · 12 de noviembre

### Prueba de extremo a extremo en la ventana de Windows

1. Se activó **Nueva bóveda** con el teclado. La ventana mostró la revisión 0.
2. Se pulsó **Añadir entrada ficticia** y luego **Guardar**. La ventana mostró dos entradas y la revisión 1 guardada.
3. Se abrió **Exportar copia**, se aceptó el diálogo **Guardar como** en la carpeta `work` y se observó «Copia cifrada exportada y comprobada».
4. Se pulsó **Cerrar bóveda** y se abrió el respaldo desde **Abrir archivo**. La ventana mostró las dos entradas ficticias y la revisión 1.
5. Se comparó el SHA-256 de la instantánea y su respaldo. Ambos tenían el valor `445DFE11EC175A77C545E59FFAC9E092461472290AFDCBBF7F61599009CA2445`.

Este recorrido valida el respaldo local en un equipo. USB físico y restauración en otro equipo siguen pendientes.

### Prueba automatizada inicial

WinForms compilado para Windows x64. Se instanció la ventana en Windows y se ejercitó la integración desde sus métodos: crear, añadir entrada, guardar, exportar, comparar el SHA-256 de original y copia, volver a abrir con dos entradas y cerrar. Pasó. Los diálogos y botones no se probaron manualmente. Se comprobó la restauración desde una carpeta de prueba del mismo equipo. USB físico, segundo equipo, material de recuperación independiente, sincronización, compartición y migración a Tauri siguen pendientes.

Ejecutado en Windows x64 con Rust 1.99.1, objetivo `x86_64-pc-windows-gnu` y MinGW-w64. La instalación de herramientas y compilación quedaron bajo `work`. Las pruebas usaron el lockfile y se ejecutaron sin descargar dependencias durante la verificación final.

| Verificación | Resultado |
| --- | --- |
| `cargo test --locked --offline` | 6 pasaron, 0 fallaron. |
| Crear, guardar, cerrar y reabrir | Conservó revisión 0. No se encontraron las cadenas de prueba del secreto, usuario y jerarquía en el archivo. |
| Autenticación | Rechazó clave incorrecta y cambios en ID, sal, nonce de envoltura, clave envuelta, nonce de carga y ciphertext. |
| Formato | Rechazó versión desconocida, cabecera truncada y archivo de más de 1 MiB. |
| Escrituras | Dos guardados produjeron nonces de carga distintos. Se rechazó sobrescribir y se verificó que los bytes originales se conservaron. |
| Generación y aprobación | Tres referencias produjeron un prefijo y propuestas distintas. Se rechazaron referencias vacías y propuestas de otra sesión o revisión. Descartar conservó revisión 0. Confirmar y guardar permitió reabrir revisión 1. |
| Demo de terminal | Cancelar creó solo el archivo inicial. Confirmar creó el segundo archivo y verificó la revisión 1. |
| Formato y revisión estática | `cargo fmt --all -- --check` y `cargo clippy --locked --offline --all-targets -- -D warnings` pasaron. |
| OpenAPI | JSON legible y referencias internas resueltas. Contrato de diseño sin servidor ni pruebas de interoperabilidad. |

El ejecutable Windows x64 se probó directamente sin añadir las herramientas de compilación al PATH. Desde la carpeta del ejecutable, usa destinos nuevos:

```powershell
.\eyrax-demo-windows-x64.exe inicial.eyrax confirmada.eyrax
```

SHA-256 del ejecutable: `EE829CA5C3E3D18627678077773170A8EF2B89438C1CBF660C78B921723B4D7F`.

La demo usa una cuenta sintética y clave maestra pública. Falta una auditoría independiente de EYRAX y confirmar la cobertura de las versiones de sus dependencias. La compartición, sync, Tauri, Android y Opera/Opera GX permanecen en diseño.

## Bóveda con varias entradas · 12 de noviembre de 2026

- `cargo test --locked --offline` pasó 7 pruebas. El caso nuevo verifica el guardado de varias entradas, el movimiento, la invalidez de propuestas antiguas, el cambio de contraseña limitado al ID seleccionado y el borrado.
- `cargo clippy --locked --offline --all-targets -- -D warnings` pasó.
- El cliente de terminal abrió una revisión 1 creada con el ejecutable original, añadió una entrada, la movió, confirmó una propuesta y guardó la revisión 4. La reapertura mostró ambas entradas. Una segunda sesión borró la entrada añadida, guardó la revisión 5 y comprobó la lista al reabrir. Todos los datos eran ficticios.
