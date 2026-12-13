# Descarga limitada del canal GitLab

6 de diciembre de 2026. Backend opcional; no registra comandos de interfaz ni instala actualizaciones.

## Flujo implementado

`GitLabChannel::download_verified` obtiene el manifiesto de una dirección fija del proyecto 89878601: `https://gitlab.com/api/v4/projects/89878601/packages/generic/eyrax-update-channel/beta/latest.json`. El manifiesto se limita a 64 KiB. Se prepara la actualización con el complemento oficial Tauri, imponiendo una versión posterior incluso si el constructor recibido permitía descensos. Antes de descargar el artefacto, se valida su URL contra la ruta del proyecto y la versión anunciada. El artefacto se limita a 512 MiB y se comprueba su firma y versión firmada antes de devolverlo.

La descarga emplea reqwest 0.13 con HTTPS, certificados normales del sistema, sin proxy ni redirecciones. Solicita `identity`, desactiva descompresión automática y rechaza contenido con otra codificación. Exige HTTP 200 y comprueba tanto el tamaño anunciado como cada bloque recibido; por ello el límite no depende de que exista `Content-Length`. La lectura usa [Response::chunk](https://docs.rs/reqwest/0.13.5/reqwest/struct.Response.html#method.chunk), con reserva de memoria comprobada. Hay plazo de conexión de 10 segundos, lectura de 10 segundos y total de 120 segundos por petición. Se revisa la cancelación cada 100 ms durante las esperas de red y antes/después de verificar la firma; ese intervalo no es garantía de tiempo real del planificador.

El acceso Bearer se aporta por operación desde código de confianza, no se guarda en el cliente ni en archivos, y no se obtiene del conector de Codex. Se valida antes de enviar peticiones; se marca la cabecera como sensible y se pone a cero el String temporal de construcción. No se garantiza borrado de las copias internas de las bibliotecas HTTP. Los errores devueltos son constantes, sin token, cuerpo de respuesta ni detalles del servidor. No hay token real ni compartido en el código. [Autenticación REST GitLab](https://docs.gitlab.com/api/rest/authentication/) y [paquetes genéricos](https://docs.gitlab.com/user/packages/generic_packages/) son las referencias del protocolo; el acceso a paquetes privados reales con los permisos de una cuenta sigue sin verificar.

Los bytes verificados permanecen en memoria dentro de `DownloadedRelease`, con acceso de lectura y sin constructor público. No se escriben archivos, no se ejecuta contenido y no se reinicia la aplicación. Esta entrega no añade inicio de sesión, renovación de token o almacenamiento de credenciales. El ejecutable normal continúa sin registrar el complemento ni el canal.

## Riesgos y fronteras

| Entrada o activo | Control aplicado | Límite pendiente |
|---|---|---|
| Manifiesto remoto | Tamaño, parser, versión posterior, destino y URL del proyecto | No está firmado por sí mismo; notas y fecha no se usan como prueba de identidad |
| Paquete remoto | Límite real de bytes y firma minisign que vincula versión | Falta instalador NSIS/MSI real firmado e inspección de su identidad |
| Credencial de descarga | Memoria por operación, cabecera sensible, dirección fija, sin redirecciones | Autenticación de cuenta, caducidad y renovación pendientes |
| Memoria y red | Límites, plazos, cancelación y errores constantes | Un paquete aceptado puede ocupar hasta 512 MiB; la firma se verifica sincrónicamente |
| Bóveda y disco | Sin cambios ni escritura por este flujo | La instalación deberá preservar datos, cambios pendientes y recuperación |

## Evidencia de desarrollo

Las pruebas iniciales fallaron porque el módulo no existía (`work/updater-download-red.log`). Al construir el cliente real se detectó la falta de proveedor TLS con la característica `rustls-no-provider`; se aplicó la inicialización ring usada por el componente oficial, conservando cualquier proveedor existente. Las pruebas HTTPS también detectaron que Windows heredaba el modo no bloqueante del listener; se corrigió el socket aceptado únicamente en el servidor de pruebas. Una regresión separada mostró que un comparador permisivo podía saltarse el rechazo temprano de una versión antigua; se impuso la comparación estricta en la preparación compartida (`work/updater-version-guard-red.log`).

Las pruebas usan servidores TLS locales con certificados efímeros para `gitlab.com`, confiados solamente por cada cliente de prueba y resueltos hacia un puerto de loopback. Se conserva la URL y la política de petición de producción. No se agregan certificados al sistema, no se contacta GitLab en estas pruebas y el token es ficticio. Las muestras de firma oficiales firman literalmente `test`, no un instalador.

Se ejercitan descarga válida en dos peticiones, firma del archivo recibido, alteración, URL ajena rechazada antes de descargar, credenciales inválidas antes de la red, cancelación previa y durante un cuerpo detenido, redirección rechazada sin conexión al destino, límite anunciado, límite por bloques sin longitud, compresión rechazada, respuesta vacía, acceso rechazado y conexión truncada. El verificador también rechaza una firma antigua criptográficamente válida que carece de versión firmada, aunque el manifiesto intente desactivar ese requisito.

## Pendiente para uso real

Publicar manifiesto y paquetes firmados; configurar la clave pública de producción; resolver el acceso individual al proyecto privado y probarlo contra GitLab; probar Windows instalado, cambio de versión, cancelación y recuperación de instalación; presentar revisión/aprobación al usuario antes de instalar. No se declara operativo el canal de actualización por superar pruebas locales del transporte.

## Resultados reproducibles

- `cargo test --manifest-path apps/tauri/src-tauri/Cargo.toml --features signed-updates --locked`: 13 pruebas de actualización en 2,06 s y 26 existentes de escritorio en 14,69 s; cero fallos y cero omitidas. Registro del espacio de trabajo: `work/updater-download-final.log`.
- `cargo clippy --manifest-path apps/tauri/src-tauri/Cargo.toml --features signed-updates --all-targets --locked -- -D warnings`: salida 0, 5,44 s (`work/updater-download-clippy.log`). Los ejecutables GNU de pruebas mantienen el aviso de enlace de manifiestos Windows; no se ha distribuido un binario nuevo.
- Cargo audit 0.23.0 sobre el lockfile y la base local: cero vulnerabilidades conocidas, un aviso de `chrono` sin mantenimiento y stderr vacío (`work/updater-download-audit.json`). El único paquete nuevo resuelto por este incremento es `tokio-macros 2.7.2`; las dependencias directas TLS y rcgen reutilizan versiones presentes.
- El árbol normal de dependencias no incluye `tauri-plugin-updater` (`work/updater-download-default-tree.log`). La característica sigue apagada por defecto.
- Graphify actualizado sin backend externo: 2556 nodos, 5599 relaciones y 150 comunidades (`work/updater-download-graphify-final.log`). Conserva los límites de extracción SQL y la diferencia de versión herramienta/guía ya documentados.

La revisión del incremento comprobó destinos autorizados antes del envío, política de redirección, configuración TLS, límites durante lectura, uso de errores sin secretos, encapsulación de bytes y ausencia de registro IPC o escritura en disco. No sustituye la auditoría integral de la beta ni las pruebas del canal real.
