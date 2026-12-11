# Inventario manual de distribución · 6 de diciembre de 2026

Se añadió una comprobación previa a publicar paquetes, basada únicamente en Python estándar. Restringe el proyecto al GitLab privado de EYRAX, valida el perfil de versión, plataforma, nombre y hash esperado y lee los archivos por bloques. No incorpora cliente de red, permisos de instalación ni almacenamiento de credenciales.

## Evidencia

- Ejecución inicial antes de implementar: fallo por módulo inexistente, conservado en `work/release-inventory-red.log`.
- **7/7 pruebas aprobadas**: inventario manual sin rutas locales, archivo alterado, rutas/streams ajenos, proyecto distinto, intento de activar instalación, plataforma repetida/extensión incoherente, campos inesperados, versiones/hashes inválidos y archivo ausente. Registro `work/release-inventory-green.log`.
- Ejecución con el ZIP Windows QR y el APK Android 0.1.11 realmente entregados: ambos coincidieron con sus hashes previamente registrados. Inventario: `outputs/EYRAX-beta-inventario-2026-12-06.json` de esta tarea.
- Segundo intento sobre el mismo inventario: rechazado con código 2; SHA-256 anterior y posterior idéntico, `46DFBCA9C0A26F94FCBC914007635972365CE2101202F58A7F8DBFC28A2193C3`. Evidencia `work/release-inventory-verified.json` y `release-inventory-repeat.log`.
- Graphify actualizado localmente sin backend IA: **2492 nodos, 5444 relaciones y 153 comunidades**. Registro `work/release-inventory-graphify.log`.

El ZIP conserva versión de producto 0.1.0; Android mantiene 0.1.11-local. No se igualaron artificialmente sus versiones para aparentar un canal común. El perfil de inventario no inspecciona archivos ZIP/APK ni autentica el recibo: coteja bytes y declara sus límites. Las comprobaciones de manifiesto Windows y firma APK siguen en sus informes propios.

## Pendiente

Esto no publica una Release de GitLab ni activa actualizaciones automáticas. Los paquetes firmados, instalador de escritorio, autorización de descarga privada, política de versiones y prueba de actualización conservando la bóveda siguen pendientes. El [contrato de distribución](adr/0005-gitlab-actualizaciones.md) conserva esos requisitos. No se modificaron los paquetes ni la interfaz y no se generó un APK nuevo.
