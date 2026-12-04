# Modelo de amenazas

Activos de fase 1: contraseña maestra, clave aleatoria, contenido y revisiones. La frontera principal está entre proceso desbloqueado, sistema operativo y archivo. El producto añade WebView, host de extensión, sitio, servidor, dispositivos y destinatarios.

| Amenaza | Control | Riesgo residual |
| --- | --- | --- |
| Robo de archivo o USB | Cifrado autenticado, clave envuelta y Argon2id con sal | Adivinación offline, tamaño e ID visibles. La clave pública de la demo permite abrir sus archivos. |
| Archivo alterado o malformado | Autenticar antes de leer carga, límite de 1 MiB y KDF fijo | Sustitución completa por instantánea válida, borrado y aperturas concurrentes costosas. |
| Corte o escrituras simultáneas | Temporal cifrado sincronizado y publicación sin sobrescritura | Durabilidad ante pérdida de energía pendiente. Rutas distintas pueden contener ramas distintas. |
| Malware o memoria expuesta | Limpieza de buffers sensibles seleccionados y sin almacenamiento en claro | Malware activo, swap, volcados y copias de bibliotecas quedan fuera de garantía. |
| Servidor o administrador hostil | Futuro: claves en cliente y operaciones autenticadas | Omisión y rollback exigen detección de revisiones. Probar aislamiento entre cuentas. |
| Invitado hostil | Futuro: claves limitadas por objeto y solo lectura | Puede copiar lo visto. La revocación controla futuras entregas. |
| Sitio o extensión hostil | Futuro: origen HTTPS exacto, acción explícita y documento vinculado | El sitio autorizado ve el secreto rellenado. Probar navegación, marcos y cambios de documento. |
| Cadena de suministro | Lockfile y documentación del alcance de revisiones | Revisar dependencias, actualizaciones y firma de paquetes antes de distribuir. |

## Canal del navegador — actualización 2026-11-21

| Amenaza | Control implementado | Límite o prueba pendiente |
| --- | --- | --- |
| La extensión se aprueba a sí misma | JSON de fetch estricto sin confirmed/approval_id; aprobación local ligada a identificador nuevo por revisión | Verificar el flujo completo en navegadores reales |
| Reutilizar aprobación anterior o cambiar documento/cuenta | Identificador nuevo, contexto exacto, revisión/sesión y ticket consumidos en Rust | El navegador todavía debe comprobar el documento vivo antes del relleno |
| Contraseña retenida entre aprobación y recogida | Solo se retiene la revisión, no una copia de contraseña | Buffers del sistema/TLS/JavaScript no tienen garantía de borrado físico |
| Bloqueo circular al cerrar y recoger simultáneamente | Weak + try_lock; no bloquear bandeja al entrar en Session; no esperar el propio hilo en Drop | Pruebas reales de carga y cierre integrado en navegadores pendientes |
| Repetir tras un fallo de red | Como máximo una liberación; ticket consumido antes de responder | No garantiza que el navegador reciba la respuesta; exige nueva solicitud |

El servidor compartido de recogida está implementado y probado con TLS real y datos ficticios. Tauri ya inicia ese modo y exige aprobación local explícita. El host y el módulo JavaScript ya admiten recogida validada; la ventana persistente v0.6.0 la invoca con revalidación antes del relleno. No usar credenciales reales.

## Android: cambio manual e historial

| Amenaza | Control implementado | Límite |
| --- | --- | --- |
| Una versión anterior se aplica sin decisión del propietario | Elegirla solo prepara una propuesta; la contraseña activa cambia mediante confirmación manual | La aplicación no comprueba que el propietario haya cambiado realmente el sitio externo |
| Una llamada directa sustituye o retira una propuesta | El puente móvil bloquea otra propuesta, añadir, guardar y cerrar sin descarte explícito; la sesión protegida exige reanudación o descarte | Un cierre del proceso pierde los cambios que solo estaban en memoria |
| Historial visible en listas o capturas | La consulta de revisiones devuelve solo identificadores; la revisión privada usa campos ocultos, sin estado guardado y ventanas protegidas | Android/JVM y un proceso comprometido quedan fuera de garantías de borrado de memoria |
| Una copia anterior conserva contraseñas retiradas | Historial cifrado con el mismo sobre autenticado; retención de hasta 20 versiones en la copia actual | Archivos y respaldos anteriores pueden conservar versiones ya retiradas; no es borrado físico seguro |

Código y alcance de pruebas: [verificación Android de historial](verificacion-android-historial.md). Solo datos ficticios; teléfono físico, accesibilidad manual y revisión criptográfica externa pendientes.

## Android: auditoría local

| Amenaza | Control implementado | Límite |
| --- | --- | --- |
| Filtrar contraseñas o hashes mediante la revisión | El puente devuelve solo identificadores y dos indicadores; resultados únicamente tras autenticación y en ventana protegida | La identidad de las cuentas y los motivos siguen siendo datos privados del propietario |
| Aplicar un cambio al seleccionar un hallazgo | La acción solo abre la cuenta; el cambio usa la propuesta y confirmación existentes | La confirmación depende de la declaración del propietario sobre el sitio externo |
| Confundir ausencia de hallazgos con ausencia de filtraciones | Criterios de longitud y repetición explícitos; no se declara una comprobación de exposición | Catálogo de filtraciones y medición/cancelación con bóvedas grandes pendientes en Android |

Código y alcance: [auditoría Android](verificacion-android-auditoria.md). La consulta usa el motor local existente; no añade tráfico de red ni dependencias.

## Android: autenticador TOTP

| Amenaza | Control implementado | Límite |
| --- | --- | --- |
| Cambiar o retirar la semilla sin aprobación | Confirmación explícita en puente y pantalla; editar datos desmarca la aprobación; una propuesta pendiente bloquea la mutación | La aplicación no verifica la configuración del sitio externo |
| El refresco mantiene la bóveda desbloqueada indefinidamente | Consulta pasiva sin renovar actividad; la primera apertura sí registra una acción del propietario | Expiración nativa simulada en prueba; falta una espera completa de cinco minutos en teléfono físico |
| Mostrar un código vencido o tras pausar | Cuenta atrás validada contra instante/validez, ocultación al vencer o retroceder reloj, cancelación al cerrar y control de generación de respuesta | El sistema no ofrece tiempo real si bloquea el hilo de interfaz |
| Fuga de semilla o código por metadatos, capturas o resultados tardíos | Solo indicador TOTP en resumen; semilla no se recupera en el formulario; campos ocultos y ventanas protegidas; limpieza de bytes también para el registro de código | No garantiza borrar todas las copias en Android/JVM, teclado externo, volcados o proceso comprometido |
| Pérdida de segundo factor al retirarlo | Confirmación y aviso de conservar otro acceso; los archivos anteriores se mantienen | Retirar de la bóveda no desactiva el segundo factor del servicio |

Compartir bóveda para contraseña y semilla concentra ambos factores bajo la misma protección. Alcance y pruebas: [TOTP Android](verificacion-android-totp.md). Solo semillas públicas y datos ficticios.
