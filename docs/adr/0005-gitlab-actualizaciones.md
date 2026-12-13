# ADR 0005: GitLab como origen de código y distribución

Fecha: 6 de diciembre de 2026. Estado: origen de código configurado; distribución automática pendiente.

## Decisión solicitada

El usuario pidió subir las actualizaciones a GitLab y utilizarlo como fuente para actualizar las aplicaciones. Proyecto privado verificado: https://gitlab.com/eyrax-group/eyrax-password-studio (89878601). El repositorio local tiene ese proyecto como origin. La conexión GitLab funciona; Git por consola aún requiere autenticación. No se exportaron credenciales del conector.

Las entregas de código se publican en la rama de integración mediante el conector, conservando archivos remotos ajenos al incremento y cotejando los bytes publicados. La [propuesta !1](https://gitlab.com/eyrax-group/eyrax-password-studio/-/merge_requests/1) reúne los cambios actuales. Una rama de código no equivale a un canal de actualización instalado.

## Distribución pendiente

Se ha incorporado un [verificador offline opcional con el complemento oficial de Tauri](../verificacion-actualizador-firmas.md). Comprueba firma y versión del artefacto suministrado y restringe su URL al proyecto autorizado. No registra el complemento en el ejecutable normal ni habilita el canal de descarga/instalación.

El incremento posterior añade el [backend de descarga limitada](../verificacion-descarga-gitlab.md), con pruebas HTTPS locales, cancelación y rechazo de redirecciones. No se ha conectado a la interfaz ni probado acceso autenticado a paquetes privados reales. No instala actualizaciones.

Existe un [instalador MSVC local de ensayo](../verificacion-instalador-msvc.md), firmado con una clave exclusiva de prueba y verificado con el componente oficial. Mantiene identidad separada y no está instalado ni publicado. No habilita el canal de producción ni aporta un certificado Authenticode.

Windows utilizará el mecanismo oficial de Tauri con paquetes firmados y HTTPS. Requiere clave pública en el cliente y clave privada de publicación fuera del repositorio. El ZIP portable experimental actual no sustituye al instalador y manifiesto necesarios. La [documentación Tauri](https://v2.tauri.app/plugin/updater/) exige firmas y describe los instaladores Windows compatibles.

Los binarios y sus manifiestos se publicarán como assets de Releases o paquetes GitLab, separados del código. Un proyecto privado necesita una descarga autenticada; no se incluirá un token compartido o personal en la aplicación. Los [assets privados de Releases](https://docs.gitlab.com/user/project/releases/release_fields/) requieren resolver esa autorización.

Android necesita su propio flujo de distribución y aprobación de instalación, manteniendo identidad y clave de firma de la aplicación. No se presupone que el actualizador de escritorio cubra Android. No se añadió permiso de Internet al APK actual ni se activó un instalador automático.

## Criterios para declarar operativo el canal

1. Instalar una versión de prueba y actualizarla con un paquete firmado desde el proyecto autorizado.
2. Rechazar firma incorrecta, artefacto modificado, destino ajeno y versión incompatible o anterior.
3. Validar acceso privado sin secretos incrustados ni enviados a un destino distinto.
4. Conservar bóveda y configuración; bloquear o preservar cambios pendientes antes de reiniciar.
5. Comprobar cancelación, pérdida de red, reintento y recuperación ante instalación fallida.
6. Registrar versión instalada y publicada, manifiesto, firma, hashes y resultado en cada plataforma admitida.

No se ha superado aún ese conjunto de pruebas. La copia Android 0.1.11 disponible en Drive es una descarga manual verificada, no el canal GitLab automático solicitado.
