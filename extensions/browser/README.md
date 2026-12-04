# EYRAX para Opera / Opera GX — v0.6.0 experimental

Solo datos ficticios. La carga de la extensión y la mensajería nativa se verificaron en Opera GX con perfil aislado y registro temporal retirado. El autorrelleno con permisos reales pasó en Opera GX sobre un sitio sintético; ver ../../docs/verificacion-opera-gx-autorrelleno.md. Opera estándar sigue pendiente. No es una beta completa ni una entrega para credenciales reales.

## Componentes necesarios

La extensión, el escritorio Tauri actualizado y un host preparado/registrado para el ID exacto que muestra la extensión. El ZIP de extensión no contiene el host EXE. La compilación normal del host deniega todos los orígenes; prepare-host.ps1 del repositorio compila para un ID explícito y prepara su manifiesto, sin registrarlo automáticamente. Usa una carpeta de compilación separada por ID para preservar el ejecutable normal que deniega todos los orígenes. Requiere el código del monorepo y su toolchain Rust. Los ZIP antiguos no son compatibles con este flujo completo.

## Flujo de prueba

Para registrar el host preparado en Windows, usa `manage-host.ps1 -Action Install -Manifest RUTA_DEL_MANIFIESTO -ExtensionId ID_EXACTO -ExpectedSha256 HUELLA_DE_COMPILACION`. Probado con PowerShell 7 (`pwsh`), sin cambiar políticas de ejecución. Requiere el ejecutable preparado junto al manifiesto; no requiere administrador. Comprueba la huella y rechaza un registro existente en HKCU/HKLM. Guarda un recibo junto al manifiesto. Para retirarlo: `manage-host.ps1 -Action Remove -Manifest RUTA_DEL_MANIFIESTO`. Conserva los archivos y rechaza borrar una configuración modificada. Después de una retirada correcta permite reinstalar. No muevas la carpeta mientras esté registrada. Estas palabras en mayúsculas representan los valores de tu preparación; no son comandos listos para pegar.

1. Desde una pestaña HTTPS con formulario compatible y vacío, abre la extensión y Abrir ventana de revisión. Mantén seleccionada esa pestaña en su ventana original.
2. En Tauri abre una bóveda ficticia e inicia Emparejar navegador para ese ID. Mantén abierto el diálogo. Su paquete privado no debe ir a archivos ordinarios, registros ni chats.
3. En la ventana de revisión comprueba origen y formulario; pega el paquete y envía la solicitud.
4. En el escritorio pulsa Actualizar solicitud, elige una cuenta del mismo sitio y revisa sus datos. Marca la autorización explícita y autoriza una entrega única.
5. Regresa a la ventana de revisión, pega de nuevo el paquete y pulsa Recoger y rellenar en el sitio. La extensión comprueba el documento/formulario de nuevo y lleva el foco al sitio original. No envía el formulario.

La revisión original y la solicitud tienen vigencia corta, de hasta 30 segundos. Revisar de nuevo no prolonga un ticket ya enviado. Cerrar, bloquear o suspender el escritorio revoca el puente. Ante un resultado incierto, revisa los campos antes de cancelar o iniciar otra solicitud. No hay reintentos automáticos de entrega.

## Alcance

Solo un formulario POST HTTPS del mismo origen, con usuario autocomplete=username y contraseña autocomplete=current-password. No admite iframes secundarios, Shadow DOM, varios formularios compatibles ni campos con valores previos. Rechaza destinos externos, overrides y campos ocultos/cubiertos o deshabilitados.

El paquete se limpia del campo al enviar; no se persiste. Las credenciales no se muestran en la ventana de extensión ni se copian al portapapeles. Se limpian referencias al completar/fallar y en respuestas tardías; JavaScript, DOM y bibliotecas no garantizan borrado físico de memoria. El sitio autorizado puede leer los valores una vez rellenados.

Se conservan solo activeTab, scripting y nativeMessaging; sin permisos globales de sitios ni almacenamiento. La dirección de la ventana contiene únicamente IDs de pestaña y ventana. El historial anterior está en README-historial.md del repositorio y no se incluye en el ZIP.

## Evidencia y límites

30 pruebas Node; renderer Edge con APIs simuladas; DOM HTTPS real con mutaciones adversas; integración Session aprobada -> TLS -> host EXE -> módulos de recogida -> DOM real de Edge, con APIs del navegador adaptadas. Esos ensayos adaptados no demuestran autorrelleno con permisos efectivos ni foco continuo. Una prueba adicional cargó la extensión habilitada en Opera GX y comprobó mensajería nativa real, sin abrir una bóveda; ver docs/verificacion-opera-gx-native.md en el repositorio. El host tiene presupuesto de proceso de 10 segundos y no conserva una bóveda abierta por su cuenta.



