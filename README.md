# EYRAX Password Studio · Beta en desarrollo

C10: [ajuste Android 8 entregado por Claude y revisado por Codex](docs/revision-android-CL03c-codex.md): ocho pruebas por API 26/36 y tres rondas de sonda por emulador aprobadas. Verificados registros, hashes, firma debug y manifiesto; Codex no repitió la instrumentación. El APK experimental CL03-c incorpora el núcleo posterior a C06. Teléfono físico, muerte real de proceso y aceptación de beta siguen pendientes. [Decisión de frontend y persistencia local](docs/adr/0006-frontend-y-persistencia-beta.md).

C07: [terminación abrupta del escritor antes/después de publicar](docs/verificacion-terminacion-escritor.md), siete pruebas dirigidas aprobadas; no cambia código de producción. Las correcciones Android 8 y separación de pruebas fueron enviadas directamente a Claude, que confirmó recepción en la misma carpeta.

Fuente del núcleo: [relectura verificada C06](docs/verificacion-escritura-verificada.md), 145 pruebas Rust aprobadas y 7 omitidas por arneses externos. Los paquetes anteriores a CL03-b aún no incluyen C06. La [revisión inicial de Claude](docs/revision-claude-2026-12-11.md) conserva el fallo histórico de CL03; su actualización para recreación API 26 está en C10. No se aprueba la beta completa.

Seguridad del servicio: [dependencia y runtime .NET 10.0.16 corregidos y probados localmente](docs/verificacion-seguridad-dotnet.md). La entrega de Claude sobre lectura concedida está integrada; el aviso inicial de su informe queda actualizado por esta verificación. No equivale a un despliegue de producción.

Avance verificado del 11 de diciembre: [ciclo instalado A → B → desinstalación](docs/verificacion-ciclo-instalador.md), con bóveda ficticia conservada; [Android 0.1.12 de Claude](docs/verificacion-android-totp-uri-apk.md), importación URI TOTP probada en API 26/36 y paquete cotejado por Codex. Esto actualiza las referencias históricas de versiones siguientes; la beta y el canal de producción siguen pendientes.

Trabajo conjunto: [reparto Codex/Claude](tasks/plan-conjunto.md), [instrucciones para Claude](CLAUDE.md) y [línea base de integración](docs/EYRAX_Linea_Base_2026-12-11.md). Cada autor mantiene archivos asignados en la misma carpeta; la revisión global se realiza a petición del usuario.

Entrega de documentación del 11 de diciembre de 2026: [plan completo de trabajo](tasks/plan.md), [36 tareas de cierre](tasks/todo.md) y [estado revisado por requisito](docs/EYRAX_Estado_2026-12-11.md). El [mapa y los archivos de consulta](https://drive.google.com/drive/folders/191U46CtZpfPzX9AycBEnkcMiaWvBVJz4) tienen una versión nueva en Drive privado, con contenido y permisos verificados. Estos documentos distinguen resultados históricos y ensayos incompletos; no declaran cerrada la beta.

Corrección del 3 de diciembre: [creación y reapertura verificadas](docs/verificacion-creacion-boveda.md), con validación de frase antes del selector y ruta del archivo guardado.

Comprobaciones adicionales: [empaquetador GNU ejecutado de principio a fin](docs/verificacion-empaquetador-tauri.md) y [67 coordenadas Maven únicas cotejadas sin avisos conocidos devueltos](docs/verificacion-android-dependencias.md). No cambia el APK ni se sustituyen los ZIP anteriores.

Escritorio Tauri: [dependencias revisadas y corrección de `url` y manifiestos GNU](docs/verificacion-dependencias-2026-11-22.md). Pasaron 20 pruebas, Clippy y una prueba básica de arranque sin abrir bóvedas. El paquete sigue siendo experimental y conserva avisos pendientes; no equivale a una auditoría criptográfica.

Compatibilidad Android 0.1.10: [cuatro recorridos completos en Android 8 y en Android 16](docs/verificacion-android-api26.md), con el mismo APK principal y el mismo controlador final. Se comprobaron respaldo, restauración, autenticación, historial, TOTP y auditoría con datos ficticios en x86_64. Los fallos intermedios del controlador y del emulador se conservan en el informe; no sustituyen pruebas físicas ni una revisión criptográfica externa.

Android local 0.1.10: [autenticador TOTP](docs/verificacion-android-totp.md), con configuración y retirada confirmadas, cuenta atrás y actualización automática. Pasaron 38 pruebas Rust, 11 Kotlin y cuatro recorridos gráficos completos en emulador. Solo semillas públicas y datos ficticios.

El proyecto contiene núcleo Rust, escritorio Tauri, cliente Windows anterior, API ASP.NET Core/PostgreSQL y extensión experimental para Opera GX. Android cuenta con un APK local con interfaz nativa, bibliotecas ARM64/x86_64 y cuatro recorridos gráficos aprobados en emulador Android 16 x86_64. Faltan funciones móviles y pruebas físicas; consulta la [verificación Android](docs/verificacion-android-totp.md). Usa únicamente datos ficticios. Consulta el [estado por requisito](docs/estado-beta.md) y la [guía actual de Tauri](apps/tauri/README.md).

Entregas recientes verificadas: [autorrelleno instalado en Opera GX](docs/verificacion-opera-gx-autorrelleno.md), [instalación reversible del conector](docs/verificacion-instalacion-conector.md) y [lectura/revocación de invitaciones desde Tauri](docs/verificacion-tauri-invitaciones.md). Estos resultados tienen alcances distintos y no prueban una beta completa.

## Prototipo inicial de fase 1

Prototipo local de terminal con una cuenta ficticia. Crea y reabre una bóveda cifrada, genera una propuesta con tres referencias y guarda una segunda instantánea solo al escribir `CONFIRMAR`. La clave maestra de demostración es pública. Usa exclusivamente datos ficticios.

Desde esta carpeta con Rust y un enlazador compatible:

```powershell
cargo test --locked
cargo run --locked --bin eyrax-demo -- inicial.eyrax confirmada.eyrax
```

Usa rutas nuevas en cada ejecución. El prototipo conserva instantáneas por separado y rechaza sobrescribirlas.

## Bóveda con varias entradas

El cliente de terminal `eyrax-local` abre instantáneas de la primera demo o inicia una bóveda ficticia nueva. Puedes listar, añadir, mover y borrar entradas de demostración, así como confirmar una propuesta para un ID específico.

```powershell
cargo run --locked --bin eyrax-local -- nueva.eyrax
cargo run --locked --bin eyrax-local -- nueva.eyrax siguiente.eyrax
```

Dentro de la demo, escribe `lista` para ver los IDs. `guardar` publica en el destino nuevo y cierra la sesión. `salir` descarta cambios en memoria. Borrar una entrada afecta a la siguiente instantánea y las copias anteriores conservan el historial. Usa exclusivamente datos ficticios.

- [Idea del proyecto](docs/EYRAX_Proyecto_Humanos.md)
- [Especificación y plan de desarrollo](docs/EYRAX_Especificacion_IA.md)
- [Reparto ChatGPT y Gemini](docs/EYRAX_Plan_ChatGPT_Gemini.md)
- [Modelo de amenazas](docs/modelo-de-amenazas.md)
- [Verificación](docs/resultados-fase-1.md)
- [Formato local](contracts/vault-local-v1.md) y [contrato propuesto de sincronización](contracts/sync-v1.openapi.json)

El núcleo y su demo están en `crates/vault`; el puente de escritorio, en `crates/desktop-session`. Los clientes y servicios implementados tienen sus instrucciones y límites en cada carpeta. `apps/android` contiene los enlaces Kotlin iniciales y su script reproducible.
