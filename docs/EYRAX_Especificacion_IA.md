# EPS-SRS-001 · Especificación y plan de implementación

Reconstruida a partir de «Investiga gestor de contraseñas», chat 6af32398-5810-83ea-b9cc-1d99c8edd2bc. Los tres archivos anunciados allí quedaron sin adjuntar. Los [ADRs](adr) registran decisiones nuevas de fase 1.

## Arquitectura y modelo

Núcleo Rust y escritorio Tauri 2 con React/TypeScript, Android nativo Kotlin, API ASP.NET Core sobre HTTPS y PostgreSQL. SQLite con cifrado por registro para persistencia del cliente después del prototipo. Las claves y secretos se mantienen en clientes autorizados. El servidor replica objetos cifrados y verifica permisos por recurso y dispositivo. Identidad de cuenta y desbloqueo de bóveda son fronteras distintas. Bitwarden y otros conectores son opcionales.

`User` y `Device` mantienen identidad, claves públicas y estado. `Vault` tiene un `owner_id` único y versión criptográfica. `Category`, `Group` y `Subgroup` organizan `SecretItem` dentro de la misma bóveda sin conceder acceso. `SecretVersion` contiene revisión y carga cifrada. Asociar identificadores, propietario, tipo y versión a cada objeto autenticado. `PasswordProposal` se vincula al elemento y a su revisión. `PasswordChange` registra la confirmación con metadatos mínimos. `Invitation` y `ShareGrant` identifican destinatario, elemento, lectura y vencimiento. `SyncOperation` incluye ID idempotente, dispositivo y revisión base. `BackupManifest` identifica formato y material de recuperación. La demo usa una sola entrada con jerarquía fija y una revisión dentro de una instantánea autenticada.

## Alcance v1 y aceptación

| ID | Capacidad | Criterio de aceptación |
| --- | --- | --- |
| RF-01 | Bóveda autónoma | Fase 1 crea y reabre offline y rechaza archivos manipulados y claves erróneas. Producto añade múltiples bóvedas, bloqueo, biometría opcional e historial y papelera cifrados. |
| RF-02 | Categorías, grupos y subgrupos | Fase 1 cifra una ruta fija. Producto permite altas y movimientos dentro de la misma bóveda. La organización jamás concede permisos. |
| RF-03 | Generador de tres referencias | Fase 1 incorpora tres caracteres mnemónicos y 24 símbolos uniformes del sistema. Producto agrega políticas por sitio, lotes y modo memorable. El material personal aporta cero bits al cálculo de entropía. |
| RF-04 | Aprobación manual | Previsualizar o descartar conserva la contraseña vigente. Solo el dueño confirma tras cambiarla en el sitio. Una propuesta de otra sesión o revisión se rechaza. |
| RF-05 | Sincronización | Dos dispositivos editan offline. Los reintentos idempotentes preservan resultado y una revisión obsoleta produce conflicto visible. Probar alta y revocación de dispositivos. |
| RF-06 | USB y respaldo | Exportar en formato cifrado con recuperación independiente. Restaurar en otro equipo y autenticar contenido antes de adoptarlo. Probar dos copias separadas e interrupciones. Una memoria común actúa como almacenamiento. |
| RF-07 | Compartición de lectura | El invitado recibe claves limitadas a elementos concedidos y carece de escritura. Revocación y vencimiento cortan futuras entregas. Una copia ya leída puede conservarse. |
| RF-08 | Auditoría | Detectar reutilización, debilidad y exposición con datos ficticios. Procesamiento local preferido. Cualquier consulta externa aplica minimización y jamás transmite la contraseña completa. La edad sola no dispara rotación. |
| RF-09 | Passkeys y TOTP | Separar autenticación de EYRAX de gestión de credenciales externas. Probar TOTP con RFC 6238. Validar alta, uso y recuperación de passkeys por origen, navegador y sistema operativo. |
| RF-10 | Extensión | Probar Opera y Opera GX primero, luego Chrome, Edge, Firefox y Brave. Verificar autorización explícita, origen exacto y documento antes de rellenar. |
| RF-11 | Integraciones | Definir capacidades verificadas por proveedor. Empezar con importación puntual. Desconectar conserva la bóveda autónoma. Validar migración de passkeys y escritura separadamente. |
| RF-12 | Cuentas públicas | Registro cerrado en piloto. Exigir pruebas de aislamiento, exportación, eliminación y recuperación independiente antes de apertura. |

## Secuencia

1. Fase 1 local. Núcleo, formato experimental, demo, contratos y pruebas negativas. Continuar con CRUD, migración a SQLite, bloqueo y puente Tauri.
2. Piloto privado. Respaldo restaurable, sincronización con conflictos, permisos y claves por objeto, auditoría local, clientes y extensión. Probar pérdida de equipo, restauración y revocación.
3. Plataforma pública. Registro, aislamiento, controles operativos y gestión de abuso. Validar diseño criptográfico, dependencias y límites de confianza antes de usar credenciales reales.

La aprobación conceptual sigue Sugerida → Seleccionada → Pendiente de cambio → Confirmada → Guardada, con cancelación o fallo. La demo reduce los primeros tres estados a una propuesta en memoria. Riesgos y controles en el [modelo de amenazas](modelo-de-amenazas.md).
