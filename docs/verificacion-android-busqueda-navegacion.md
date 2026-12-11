# Android 0.1.4 local — búsqueda y navegación

Entregable: `outputs/EYRAX-Android-local-v0.1.4-debug.apk`, fuera del repositorio.

SHA256: `7FF8F5F5E9143446CEF77BCF37E8553FACC50B43C6F6CA6FCE32203FCACDB6A4`.

Versión 0.1.4-local, código 5; firma debug, ARM64/x86_64 y minSdk 26. Prueba real en emulador Android 16 AOSP x86_64. Solo datos ficticios; la beta continúa incompleta.

## Implementación

La búsqueda recorre título, usuario, sitio, categoría, grupo y subgrupo. Ignora mayúsculas y espacios exteriores de la consulta; busca el texto como una subcadena, sin expresiones regulares ni consultas remotas. No consulta contraseñas, semillas ni códigos TOTP. El objeto Kotlin `EntryBrowser` recibe únicamente `MobileEntry`, cuyo contrato no contiene esos secretos. No crea un índice ni escribe consultas en disco.

La navegación usa tres componentes exactos: categoría, grupo y subgrupo. Los grupos con el mismo nombre bajo categorías distintas se mantienen separados. Los botones del siguiente nivel incluyen solo rutas con entradas que coincidan con la búsqueda actual. «Subir un nivel» conserva la búsqueda; «Ver todas las entradas» limpia búsqueda y ubicación. La selección se limita a los resultados: si no hay coincidencias, no aparece una cuenta anterior ni su botón de consulta.

Al proteger o pausar la actividad se limpian los filtros, la selección y los campos de la pantalla; se liberan referencias de controles retirados. Al reanudar se exige la frase maestra y se vuelve a todas las entradas. Esto no garantiza el borrado físico de todas las copias gestionadas por Android/JNA/IME.

Las acciones explícitas de buscar, navegar y seleccionar renuevan la actividad del motor. Las consultas periódicas y el renderizado no la renuevan. La operación nueva no desbloquea una sesión cerrada o protegida. Se mantienen las funciones de edición, organización, propuestas recuperables y respaldo cifrado anteriores.

## Pruebas ejecutadas

Registros en work, fuera del repositorio.

| Comprobación | Resultado | Evidencia |
| --- | --- | --- |
| Rust móvil: sesión, recuperación, organización y actividad explícita | 8 aprobadas | `mobile-browser-regression.log` |
| Kotlin/JVM: puente Rust real | 3 aprobadas | `android-browser-NativeVaultTest-results.xml` |
| Kotlin/JVM: filtrado de metadatos y rutas | 2 aprobadas | `android-browser-EntryBrowserTest-results.xml` |
| Recorrido gráfico con motor y selector de documentos reales | 1 aprobada, 61,698 segundos | `android-browser-flow-final.log` |
| Android Lint | No issues found | `android-browser-lint-results.txt` |
| Clippy de motor/sesión/móvil, todos los targets, advertencias como errores | Aprobado | `mobile-browser-clippy.log` |
| Firma debug, alineación ZIP de 16 KB, ningún permiso solicitado | Aprobado | `android-browser-signature.log`, `android-browser-alignment.log`, `android-browser-permissions.log` |
| Cuatro bibliotecas del APK final, ARM64/x86_64 | Segmentos ELF LOAD alineados al menos a 16 KB | `android-browser-native-review.json` |

Las pruebas Kotlin cubren coincidencias por campos, mayúsculas, espacios exteriores, rutas de tres niveles, nombres repetidos bajo padres distintos, combinación de texto y ubicación, ausencia de resultados y rechazo de profundidad superior a tres. Sus datos son metadatos sintéticos; estas dos pruebas no llaman a la biblioteca nativa. Las tres pruebas de `NativeVaultTest` sí ejecutan Rust real.

La prueba Rust nueva retrocede la actividad 299 segundos, ejecuta una navegación explícita y comprueba que dos segundos después no vence la sesión. También rechaza la acción con la bóveda cerrada o suspendida. No es una espera física de cinco minutos. La prueba previa de vencimiento por consultas pasivas sigue pasando.

El recorrido Android añade dos cuentas ficticias, ubica grupos «Equipo» bajo categorías diferentes y navega por los tres niveles. Verifica que la cuenta de la otra categoría desaparece de los resultados, que buscar la contraseña conocida produce cero coincidencias en estos datos y que no aparece el botón de consulta anterior. Prueba búsqueda por mayúsculas, limpieza de consulta/ruta en la misma actividad al pausar/reanudar y continúa con propuestas, bloqueo, reapertura y respaldo/restauración mediante el selector real.

## Fallo encontrado y corrección

Los primeros recorridos fallaron al desplazar «Consultar contraseña». Añadir una espera de diseño no bastó. El diagnóstico registró un control de 126 píxeles de alto junto al borde inferior completo de una ventana de 2400 píxeles (`android-browser-diagnostic-flow.log`).

La zona segura estaba aplicada como padding al propio ScrollView. Se trasladó a un contenedor exterior para reducir el área real desplazable y se incluyó el espacio del teclado. El recorrido final pasó manteniendo el requisito de visibilidad de Espresso antes de pulsar; no se rebajó ese umbral ni se sustituyeron pulsaciones por llamadas al motor. Los registros iniciales se conservan en `android-browser-flow-first.log`, `android-browser-flow-second.log` y el diagnóstico. El APK anterior al arreglo quedó únicamente en work.

| Antes | Después | Motivo |
| --- | --- | --- |
| Lista sin filtro | Campo etiquetado, acción Buscar y contador | Localizar cuentas por metadatos |
| Ruta solo editable | Navegación por tres niveles y retorno al nivel anterior | Explorar grupos sin confundir padres |
| Selección anterior tras filtrar | Selección dentro de resultados o ninguna | Evitar consultar una cuenta que quedó fuera |
| Controles junto al borde de barras del sistema | Área desplazable dentro de un contenedor con insets | Mantener controles visibles y pulsables |
| Navegación sin registrar intención | Actividad explícita separada del sondeo | Conservar el bloqueo por inactividad sin renovarlo automáticamente |

## Reproducción y límites

Construcción: `apps/android/build-local-apk-windows.ps1` con WorkDirectory, JavaDirectory, AndroidSdk y Destination nuevo. Registros `android-browser-build.log` y `android-browser-build-final.log`. Las pruebas de instrumentación se recompilaron también por separado con el mismo entorno de firma. El helper `test-core-windows.ps1` comprueba tres pruebas nativas y dos de metadatos. La clase instrumentada continúa siendo `LocalVaultFlowTest`, sobre la sesión EYRAX aislada con servidor ADB 60605 y serial emulator-5568. El APK entregado coincide con el archivo instalado en la prueba final.

El emulador propio, QEMU y el servidor ADB quedaron detenidos: `android-browser-cleanup.json`. Mapa de código actualizado localmente sin servicios externos: 2170 nodos, 4618 relaciones y 127 comunidades, en `graphify-android-browser.log` y `graphify-out/graph.html`.

No hay búsqueda aproximada ni normalización de acentos, orden personalizado o navegación por el botón Atrás del sistema dentro del árbol. Se usa «Subir un nivel». Faltan papelera, historial, cambio manual fuera del generador, auditoría, TOTP, sincronización, compartición y passkeys/autofill en Android. También teléfono ARM64, API 26 físico, teclado/accesibilidad manuales, USB físico y fallos de proveedores externos. No se acredita borrado físico de memoria ni auditoría criptográfica externa. No usar credenciales reales.
