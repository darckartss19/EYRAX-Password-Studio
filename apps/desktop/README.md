# Escritorio de Windows

Para generar el ZIP desde el código, ejecuta `build-windows.ps1` con una carpeta de trabajo existente y una ruta nueva para el ZIP. El equipo necesita Rust para `x86_64-pc-windows-gnu`, su enlazador y el compilador de .NET Framework de Windows. El script compila los seis ejecutables, usa las dependencias fijadas en `Cargo.lock` y muestra el SHA-256 del ZIP.

Agrega `-Optimized` para compilar la ventana con optimización y los auxiliares Rust en perfil `release`.

**Proponer contraseña** recuerda por entrada la longitud (20–64) y si admite guion y guion bajo, una vez confirmada la contraseña. Cancelar conserva las reglas anteriores. El diálogo precarga las reglas guardadas; las entradas sin configuración usan 28 caracteres y símbolos permitidos. Cambiar una contraseña manualmente o recuperar una histórica mantiene las reglas del generador. Se cifran con la entrada y viajan en respaldo y sincronización; no se envían en archivos compartidos. El comando privado `politica ID` permite consultar esos ajustes. La compatibilidad con las reglas concretas de cada sitio debe comprobarse; todavía no hay configuración de caracteres personalizados o mínimos por clase.

**Historial** muestra las revisiones en las que se sustituyeron las últimas 20 contraseñas de la entrada seleccionada. Selecciona una revisión y pulsa **Revisar**: la contraseña anterior permanece oculta hasta marcar Mostrar contraseña. Continuar y la confirmación manual son necesarios para recuperarla; guarda después. Al recuperar una contraseña, la que estaba vigente pasa al historial. La contraseña más antigua sale del historial al superar 20 versiones. Este historial viaja cifrado en respaldos y sincronización, se conserva al enviar una entrada a papelera y se excluye de las copias compartidas. Los clientes antiguos sin soporte de historial rechazan el archivo con ese campo. El historial no incluye cambios de título, usuario o URL.

**Quitar** envía la entrada a la papelera cifrada. Abre **Papelera**, selecciona la entrada y pulsa **Restaurar**; guarda después para conservar el cambio. Las entradas en papelera cuentan para el límite de 128 y viajan en respaldos y sincronización. El motor de consola permite `papelera`, `restaurar ID` y `purgar ID` (requiere escribir `PURGAR`). Purgar afecta a la revisión actual: las copias previas pueden conservar los datos. Los clientes anteriores a esta función rechazan archivos que contienen papelera; no deben usarse para editarlos.

**Importar JSON** acepta una exportación personal sin cifrar de Bitwarden con datos ficticios. Crea una bóveda cifrada independiente y solicita una nueva frase maestra. Incluye título, usuario, contraseña, primera URL y perfiles TOTP compatibles. El resumen cuenta los perfiles que requieren revisión. Passkeys, notas y otras clases de objetos quedan fuera de este flujo.

```powershell
& ./apps/desktop/build-windows.ps1 -WorkDirectory F:/gpt/eyrax/work -Archive F:/gpt/eyrax/outputs/EYRAX-beta-windows-x64.zip
```

**Descargar** y **Descargar con clave transferida** autentican hasta 32 páginas por operación y guardan una sola instantánea al terminar. Si quedan páginas pendientes, vuelve a pulsar **Descargar** con la misma clave. Una página inválida impide guardar los cambios de esa operación.

Para conceder acceso temporal, guarda la bóveda, selecciona una entrada y pulsa **Publicar invitación**. Indica servidor, token del propietario, identificadores de bóveda e invitado y vigencia en horas. Envía el identificador y el código por canales separados. Usa **Revocar invitación** con el identificador para impedir futuras descargas.

Si recibiste una invitación administrada, pulsa **Abrir invitación** e introduce el servidor HTTPS, el identificador, tu token de invitado y el código separado. EYRAX descifra la copia en el equipo y la muestra en la vista de solo lectura. Si la invitación venció o se revocó, el servidor impide volver a descargarla.

Para compartir una credencial ficticia, guarda la bóveda, selecciona la entrada y pulsa **Compartir entrada**. Envía el archivo y su código por canales distintos. El destinatario puede usar **Abrir copia compartida** con el archivo y el código. La ventana oculta la contraseña hasta que se solicite mostrarla. La copia funciona sin conexión y el destinatario puede conservar lo que lea.

El prototipo gráfico actual usa WinForms como paso intermedio y ejecuta el motor Rust local. Abre `EYRAX-Studio.exe` desde `outputs`. Mantén `eyrax-local-windows-x64.exe` en esa misma carpeta. Los archivos guardados se crean en `work`, junto a `outputs`.

Crea una bóveda ficticia o abre una de las demos anteriores. Usa la lista y los botones para añadir, mover o quitar una entrada y aprobar una propuesta. Guarda para conservar los cambios. Para el primer flujo de fase 2, usa **Exportar copia** y elige una carpeta o unidad USB. La aplicación autentica la copia antes de publicarla. Puedes abrirla con **Abrir archivo**. La copia mantiene la clave pública de demostración y debe contener solo datos ficticios.

Plan: desbloqueo, bloqueo, CRUD y confirmación manual. Claves y persistencia en Rust. Comandos mínimos al WebView con permisos explícitos.

En **Sincronizar**, las acciones **Autorizar dispositivo** y **Revocar dispositivo** requieren el origen HTTPS, el identificador del dispositivo y un token con permiso de administración. Puedes ejecutarlas con la bóveda cerrada. La revocación pide confirmación y corta el acceso al servidor del dispositivo. Las copias descargadas permanecen en el dispositivo.

Para trasladar una clave en la demo, selecciona **Exportar clave cifrada**, indica la bóveda y el dispositivo de destino y guarda el archivo `.eyrax-key`. Envía el código que muestra EYRAX por un canal distinto al del archivo. En el equipo nuevo, abre o crea una bóveda ficticia y guárdala. Selecciona **Descargar con clave transferida** e introduce el servidor HTTPS, los dos identificadores, el token del equipo nuevo y el código. Selecciona el archivo cifrado para descargar y abrir la copia sincronizada.

Después de editar y guardar en el equipo nuevo, usa **Enviar con clave transferida** con el mismo archivo y código. EYRAX usa la clave dentro del motor de sincronización y muestra la revisión confirmada por el servidor.

Si aparece un conflicto, usa **Guardar copia remota con clave transferida** con el mismo archivo y código. EYRAX guarda una copia cifrada en la carpeta de trabajo para que puedas revisar la versión del servidor. La bóveda abierta conserva tus cambios locales.
