# EYRAX Password Studio · Beta en desarrollo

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


## Estado del proyecto

Este proyecto de código abierto está en fase de pruebas.

## Licencia

El código del proyecto se publica bajo la [licencia MIT](LICENSE).
Los scripts y el JAR de Gradle Wrapper conservan la [licencia Apache 2.0](apps/android/gradle/wrapper/LICENSE-Gradle.txt).
