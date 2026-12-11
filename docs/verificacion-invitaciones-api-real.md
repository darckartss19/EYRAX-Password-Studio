# Invitaciones: puente Rust, HTTPS y PostgreSQL reales

Verificado el 21 de noviembre de 2026 con datos ficticios. La prueba `sync::tests::shares_against_api` del puente de escritorio pasó contra ASP.NET Core 10/Kestrel y PostgreSQL 17.7 en dos instancias aisladas: configuración general y piloto privado con propietario único.

## Alcance demostrado

- Exportación de una entrada cifrada desde Session, conservando otra entrada fuera de la copia.
- Publicación por el propietario, confirmación requerida y rechazo del mismo UUID duplicado (409).
- Lectura y descifrado por el destinatario; el propietario no puede usar el endpoint de lectura destinado al invitado. Código incorrecto rechazado.
- Invitado sin permisos de publicar ni revocar: 409/404 en configuración general; 401 en piloto privado. La lectura expresamente concedida sigue disponible en privado.
- Revocación del propietario corta la siguiente entrega (404).
- Vencimiento de quince segundos: lectura inicial correcta y entrega rechazada después del plazo real.
- Archivo compartido y resumen de la bóveda local conservados tras todo el recorrido.

Los JWT se firman con una clave RSA efímera de la fixture y la metadata de identidad es sintética. Las peticiones usan HTTPS real y certificado efímero aceptado únicamente por el cliente de pruebas para `127.0.0.1`; no se instaló una raíz de confianza del sistema. Esto no valida un proveedor de identidad ni un despliegue de producción.

## Evidencia y reproducción

- Compilación .NET: `work/shares-api-dotnet-build.log`, cero errores y advertencias.
- Compilación del ejecutable Rust: `work/shares-api-rust-build.log`.
- Ejecución general: `work/shares-api-integration.log`, exactamente una prueba Rust aprobada.
- Ejecución privada: `work/shares-api-private.log`, exactamente una prueba Rust aprobada.
- Prueba negativa del lanzador: `work/shares-api-zero-test-negative.log`; un filtro válido pero ausente del ejecutable produce cero pruebas y el lanzador lo rechaza. Su salida no cuenta como fallo del producto ni como ejecución de integración aprobada.
- Clippy del workspace completo, todos los targets/features y `-D warnings`: PASS, `work/shares-api-clippy.log`.
- Resumen de resultados y limpieza comprobada: `work/shares-api-summary.json`.
- Graphify local: 1567 nodos, 3156 relaciones, 80 comunidades.

Las rutas `work/` son relativas a la carpeta principal de trabajo. Para repetir, seguir `services/sync/README.md`: compilar las pruebas del puente, seleccionar su ejecutable en `EYRAX_RUST_TLS_TEST`, establecer `EYRAX_RUST_TLS_FILTER=sync::tests::shares_against_api` y llamar a `services/sync/test-api.ps1` con rutas explícitas. El modo privado usa el UUID de propietario sintético indicado allí. La prueba se marca `ignored` para evitar que la suite ordinaria intente acceder a una API externa.

## Correcciones del lanzador

Se añadió comprobación previa de `initdb`, `pg_ctl`, `psql`, runtime y ensamblado. La distribución incompleta de PostgreSQL se rechazó sin crear un clúster en la prueba negativa. El arranque de PostgreSQL ahora redirige salida a archivos separados y espera solo al proceso `pg_ctl`, evitando que las tuberías heredadas del servidor retengan PowerShell.

El primer intento con una distribución sin `psql` se interrumpió después de diagnosticar el problema; se detuvo explícitamente esa instancia aislada. Las ejecuciones siguientes usaron la distribución completa. Las cuatro carpetas de clúster de este trabajo quedaron sin `postmaster.pid` ni archivo de contraseña de arranque; tampoco quedó un proceso PostgreSQL activo en la comprobación posterior. Se conservan los datos sintéticos para inspección.

## Límites

Esta es una integración del puente usado por Tauri, no un clic completo en la interfaz con selector nativo. La interfaz y el puente nativo WebView2 tienen sus comprobaciones separadas en `verificacion-publicacion-tauri.md`. Falta combinar ese recorrido gráfico con esta API, probar pérdida de respuesta con servidor real, equipos físicos e identidad de producción. No se regeneró el ZIP, porque esta entrega modifica las pruebas y su lanzador. La beta completa continúa pendiente.
