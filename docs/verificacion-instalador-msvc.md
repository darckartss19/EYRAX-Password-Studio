# Instalador Windows MSVC de prueba

6 de diciembre de 2026. Paquete local con clave exclusiva de prueba; no habilita el canal de actualizaciones ni acredita una instalación completa.

## Construcción

El script `apps/tauri/build-installer-test-windows.ps1` copia el código necesario a una carpeta nueva de trabajo y compila allí con el destino oficial `x86_64-pc-windows-msvc`. La copia separada impide que el CLI o la configuración de empaquetado reescriban el proyecto original. Registra hashes SHA-256 de 73 archivos de código seleccionados y copia también los manifiestos del workspace y el perfil. Conserva la versión normal 0.1.0 y `bundle.active=false` del proyecto original.

El perfil de prueba usa nombre `EYRAX Password Studio Pruebas`, identificador `studio.eyrax.passwords.pruebas` y una versión explícita `N.N.N-test.N`, con números ASCII canónicos y longitud limitada. Produce NSIS para el usuario actual, sin elevación deliberada ni descarga del runtime WebView2: requiere que WebView2 ya esté instalado. No añade arranque automático. Se reutiliza el icono existente, sin rediseño gráfico.

Antes y después de empaquetar se comprueba el manifiesto del ejecutable de aplicación: un recurso #1, activación Windows válida, `asInvoker`, sin UIAccess, controles comunes v6 y rutas largas. El CLI puede parchear el tipo de paquete en el binario antes de incluirlo en NSIS.

Se requiere Tauri CLI 2.13.0, Rust con ese destino, Visual Studio Build Tools x64 y Windows SDK. En esta máquina se identificaron MSVC 14.44.35207 y SDK 10.0.26100.0. El host Rust GNU necesita también `dlltool` durante la compilación de herramientas del host; el script incorpora el MinGW existente del directorio de trabajo antes de inicializar Visual Studio.

El CLI procede del [release oficial tauri-cli-v2.13.0](https://github.com/tauri-apps/tauri/releases/tag/tauri-cli-v2.13.0). ZIP `cargo-tauri-x86_64-pc-windows-msvc.zip`, SHA-256 comprobado frente al digest publicado: `BC23EF46BD4FA12D8492A7B47C671B3DA91AAFF1599D127A39782D6FBD87D154`. Se revisó su contenido: ejecutable, README y licencias MIT/Apache. El CLI descarga NSIS y el complemento NSIS desde sus fuentes oficiales con las verificaciones incorporadas por Tauri; las herramientas se mantienen en el destino local de compilación.

## Firma y prueba de integridad

Se generó una clave nueva exclusivamente para este ensayo, fuera del repositorio y en una carpeta de trabajo con herencia ACL desactivada y acceso solo del usuario actual. No es una clave de producción y no se publica. El script exige una clave privada fuera del repositorio y archivos regulares. No pasa su contenido por argumentos ni lo copia al entregable. La configuración temporal incluye únicamente la clave pública; no registra el complemento en la aplicación.

El CLI crea la firma minisign de actualización incluyendo la versión firmada. Tras generar el instalador, el script ejecuta `verify-signed-installer`, que comprueba archivo regular, límites de lectura y cabecera PE básica, y utiliza el verificador oficial de Tauri del proyecto con la clave pública suministrada. También modifica un byte en memoria y exige su rechazo. No modifica ni ejecuta el instalador durante esa comprobación.

El recibo final solo se emite si firma, rechazo de bytes alterados y versión coinciden. Incluye hash del instalador, identidad de prueba y los indicadores separados `installed=false` y `channelPublished=false`. La firma minisign no es Authenticode: el instalador carece de certificado Windows de editor. Puede producir avisos de Windows; no se declara listo para distribución pública.

## Uso reproducible

Con `CARGO_HOME`, `RUSTUP_HOME` y `PATH` apuntando al toolchain, ejecutar desde PowerShell el script con `-WorkDirectory`, `-DestinationDirectory` nueva, `-TauriCli`, `-PrivateKeyPath` y `-PublicKeyPath`. El script utiliza una clave de ensayo sin contraseña; no es una herramienta para custodiar claves de producción. La versión predeterminada es `0.1.1-test.1` y el perfil es debug.

El destino contiene instalador, `.sig`, clave pública de prueba, manifiesto candidato, verificación y recibo. La URL del manifiesto describe el futuro paquete del proyecto GitLab, pero no demuestra que se haya publicado. No se incluyen claves privadas ni credenciales reales.

## Regresiones detectadas

La primera compilación no encontraba `dlltool` del host GNU, aunque el destino fuera MSVC (`work/installer-msvc-host-tools-red.log`). La siguiente detectó que el contexto generado con configuración de plugin necesita `serde_json` como dependencia normal; las pruebas anteriores lo tenían disponible como dependencia de desarrollo (`work/installer-msvc-config-red.log`). Se corrigió el manifiesto sin actualizar versiones de dependencias.

Seis pruebas del script comprueban rechazo antes de compilar: versiones mal formadas, destino existente, clave privada dentro del repositorio, directorio como clave, clave pública demasiado grande y formato de clave pública incorrecto. Inicialmente se detectaron versiones con ceros iniciales y dígitos Unicode admitidas por la expresión; se corrigieron con números ASCII canónicos (`work/installer-script-red.log`).

## Pendiente

Instalación, desinstalación y actualización de una versión instalada; conservación de bóveda y cambios pendientes; verificación de recuperación tras fallos; distribución autenticada real en GitLab; aprobación gráfica de instalación; clave pública y custodia de firma de producción. Ni una firma correcta ni el empaquetado sustituyen esas pruebas.

## Resultados y archivos

- Instalador `EYRAX-test-0.1.1-test.1-x64-setup.exe`: 4 251 015 bytes, SHA-256 `139EE8CE569CF6FCBEB05D9D078B8B122B2DA6491A696F014EAF4608C21C4087`.
- ZIP `EYRAX-instalador-MSVC-firma-prueba-2026-12-06.zip`: 4 235 491 bytes, SHA-256 `BEC58A819F3B1D5D2E463F49770905AF85F5C0D914AC3236C742E0C46E663D54`. Sus seis entradas se inspeccionaron y el hash del instalador dentro del ZIP coincide. Contiene solo instalador, firma, clave pública, manifiesto candidato y dos recibos.
- La verificación ejecutada con MSVC sobre ese archivo aceptó la firma y versión, y rechazó la alteración de un byte. `signature-verification.json` y `build-receipt.json` del paquete registran `signatureVerified=true` y `installed=false` por separado. Evidencia adicional: `work/installer-delivery-verified.json` y `work/installer-msvc-final-build.log`.
- Los manifiestos nativos de aplicación e instalador tienen un único recurso #1 y activación válida. Ambos solicitan `asInvoker`; el de aplicación conserva además controles comunes v6 y rutas largas (`work/installer-native-manifests.json`). Esta comprobación lee recursos; no ejecuta el instalador.
- Seis pruebas del script aprobadas en 7,734 s (`work/installer-script-final.log`).
- Trece pruebas de actualización y 26 de escritorio aprobadas con MSVC, sin fallos ni omisiones; 2,05 s y 14,59 s respectivamente (`work/installer-msvc-tests.log`). Los mismos 39 casos se ejecutaron también con el host GNU; son 39 casos distintos, no 78 pruebas diferentes.
- Clippy con MSVC, todos los targets y `-D warnings`: salida 0, 1 min 15 s (`work/installer-msvc-clippy.log`). Clippy GNU también pasó en 9,87 s. Comando MSVC: `cargo clippy --manifest-path apps/tauri/src-tauri/Cargo.toml --target x86_64-pc-windows-msvc --features signed-updates --all-targets --locked -- -D warnings`.
- El lockfile no cambió respecto al commit GitLab `c5bbc7b7bcf20ec5d258729bcebf51a0721c3540`: blob Git sin filtros `deb162dbcef729cac9eb4e023da01dd89d6e8b71`. Se conserva la auditoría anterior de ese mismo contenido: cero vulnerabilidades conocidas y un aviso `chrono` sin mantenimiento; no se presenta como una auditoría nueva.
- Graphify actualizado localmente, sin backend externo: 2574 nodos, 5634 relaciones y 154 comunidades (`work/installer-graphify.log`). No es un mapa semántico completo de todos los formatos del proyecto.
