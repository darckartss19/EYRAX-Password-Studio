# Cliente Tauri: criterios visuales y de interacción

UI/UX Pro Max recomendó minimalismo y alto contraste para una herramienta profesional; se descartó su patrón de página comercial por no corresponder a una bóveda. Se usa una estructura de trabajo con barra lateral verde oscura, lista de credenciales y panel de detalle; Segoe UI del sistema y recursos locales. No hay animaciones para las acciones frecuentes de teclado.

| Antes | Después | Motivo |
| --- | --- | --- |
| Boceto textual de Tauri | Lista y detalle con estado de revisión visible | Mostrar selección y cambios pendientes |
| Contraseña en detalle general | Acción explícita abre un campo oculto | Evitar exposición incidental |
| Aprobación conceptual | Casilla de cambio externo y botón desactivado hasta marcarla | Separar generación de actualización |
| Cierre ambiguo de propuesta | Escape y Descartar cancelan; limpiar el campo al cerrar | Respetar cancelación |
| Sin edición u organización en Tauri | Formularios separados precargados, con Cancelar | Preservar la contraseña y distinguir cambios de datos y ubicación |
| Sin recuperación local en Tauri | Quitar con confirmación y papelera con restauración | Hacer reversible la retirada de una entrada |
| Error solo detrás del modal | Alerta dentro del diálogo activo | Mostrar el fallo junto a la tarea que lo produjo |
| Sin recuperación en Tauri | Exportar, verificar y restaurar con frases separadas y campos repetidos | Evitar confundir el guardado normal con un respaldo independiente |
| Operación larga sin respuesta dentro del modal | Texto Procesando y aria-busy en el diálogo activo | Comunicar el trabajo sin animaciones ni cambios de disposición |
| Frases visibles sin control | Campos ocultos al abrir, Mostrar frases opcional y limpieza al terminar | Limitar exposición incidental y permitir revisar la escritura |
| Sin cambio manual o historial en Tauri | Contraseña repetida, lista solo de revisiones y propuesta oculta con aprobación | Separar consulta, previsualización y cambio confirmado |
| Foco siempre devuelto al generador | Volver a la acción concreta que abrió la propuesta | Mantener continuidad del teclado en cambio manual e historial |
| Sin TOTP en Tauri | Semilla oculta, parámetros explícitos y consulta de código separada | Distinguir configuración de uso |
| Código temporal sin vencimiento visible | Contador sin anuncios continuos y limpieza al vencer/cerrar | Evitar mantener un código obsoleto visible |
| Consulta de solo lectura dejaba Procesando | Recuperar el estado de la bóveda cuando termina sin mutación | Dar respuesta coherente después de consultar |
| Código sin identidad en el modal | Incluir el título de la entrada y limpiarlo al cerrar | Mantener visible el contexto de la consulta sin dejar metadatos en el diálogo cerrado |
| Sin auditoría en Tauri | Hallazgos por identificador y motivo, sin contraseñas | Revisar problemas sin revelar secretos |
| Resultado vacío podía confundirse con seguridad total | Mensaje limitado al alcance de las comprobaciones | Evitar garantías que el análisis no demuestra |
| Hallazgo sin siguiente acción | Seleccionar la entrada y enfocar su título | Revisar metadatos antes de decidir un cambio manual |
| Sin compartición de archivos en Tauri | Copia de una entrada con alcance y código independiente explícitos | Identificar qué se entrega |
| Copia confundible con una bóveda editable | Vista separada marcada Solo lectura y sin acciones de escritura | Mantener separado el permiso de lectura |
| Código persistente en una ventana cerrada | Campo oculto, Mostrar opcional y limpieza al cerrar | Limitar exposición y explicar que debe conservarse por separado |
| Sin importación en Tauri | Frase nueva repetida y selección de JSON y destino nuevo | Separar migración de apertura y respaldo |
| Fallo podía perder el contexto actual | Conservar sesión ante error y bloquear importación con cambios sin guardar | Mantener recuperable el trabajo previo |
| Importación sin alcance visible | Explicar campos admitidos e informar importadas, omitidas y TOTP | Evitar interpretar una migración parcial como copia completa |
| Bóveda abierta indefinidamente | Suspender tras inactividad con aviso inicial | Reducir exposición de una sesión abandonada |
| Bloqueo podría perder cambios sin guardar | Conservar snapshot cifrado en memoria y pedir frase al reanudar | Separar protección temporal de descarte y explicar pérdida al cerrar el proceso |
| Modal con secreto tras suspensión | Cerrar diálogos, limpiar campos y enfocar frase maestra | Evitar que un secreto visible sobreviva al cambio de estado |
| Copia compartida sin bóveda quedaba visible | Cerrar y limpiar al vencer inactividad, sin ofrecer reanudación | Exigir archivo y código de nuevo para consultar |
| Aviso de privacidad podía perderse en IPC | Repetir aviso hasta que el frontend confirme su limpieza | Mantener el estado de vencimiento durante un fallo transitorio |
| Sin descarga en Tauri | Formulario con origen, dispositivo y paquete cifrado | Hacer explícito el destino de la sincronización |
| Token y código quedaban en formularios | Campos ocultos limpiados al enviar/cerrar | Reducir exposición incidental; no garantiza borrado administrado |
| Descarga sin resultado claro | Informar copia creada, ausencia de cambios o páginas pendientes | Distinguir guardado de operación sin novedades |
| Sin envío en Tauri | Enviar copia cifrada con operación pendiente guardada previamente | Hacer recuperable un resultado remoto incierto |
| Reintentar podía crear otra operación | Opción explícita de elegir el archivo pendiente existente | Conservar identidad y bytes del envío original |
| Error podía interpretarse como no enviado | Aviso de falta de confirmación local y conservación del pendiente | No prometer un resultado remoto que todavía no se verificó |
| Sin administración de dispositivos en Tauri | Acciones por UUID y token con permiso explícito | Distinguir autorización de servidor y datos locales |
| Revocación confundible con borrar copias | Confirmación obligatoria con alcance visible | Explicar que las copias y claves ya entregadas permanecen |
| Token administrativo quedaba en el formulario | Campo oculto limpiado al enviar/cerrar | Reducir exposición incidental sin prometer borrado administrado |
| Preparar claves requería una herramienta externa | Paquete nuevo o transferencia existente en una ventana propia | Completar la preparación local de dispositivos |
| Clave nueva confundible con recuperación | Confirmación de bóveda remota nueva y rechazo si hay checkpoint | Evitar sustituir silenciosamente una clave existente |
| Transferencia confundible con solo lectura | Explicar que entrega la clave de sincronización y separar Compartir entrada | Hacer visible el alcance de lo entregado |
| Código nuevo expuesto o persistente | Mostrar opcional, conservación separada y limpieza al cerrar | Limitar exposición y hacer explícita la recuperación del paquete |
| Conflicto sin acceso separado a la versión remota | Guardar copia remota sin adoptar sus datos | Conservar el trabajo local durante la revisión |
| Acción disponible sin punto de sincronización | Deshabilitar sin checkpoint y validar también en Rust | Explicar el requisito sin abrir selectores inútiles |
| Copia parcial confundible con revisión final | Aviso explícito de revisiones pendientes y copia no adoptada | Evitar presentar una recuperación parcial como resolución completa |
| Revisión requería sustituir la bóveda abierta | Comparación de metadatos por ID sin aplicar cambios | Conservar contexto local y propuestas pendientes |
| Comparación podía revelar valores secretos | Solo señales de diferencia, sin contraseñas, semillas ni historial | Mostrar qué requiere revisión sin exponer su contenido |
| Resultado sin contexto de procedencia | Checkpoints y aviso de cambios posteriores en la copia | Distinguir archivo elegido de estado actual del servidor |
| Paneles demasiado estrechos | Dos columnas que pasan a una bajo 620 px | Mantener legibilidad y foco en la vista compacta |
| Resolución podía aplicar una mezcla implícita | Elección completa por ID, con opción Ambas u Omitir | Evitar deducir identidad o campos por coincidencia de ID |
| Contraseña de copia podía adoptarse sin revisión | Confirmación por contraseña activa diferente o nueva, más aprobación general | Conservar la intervención manual antes de actualizar datos |
| Cambiar una elección conservaba aprobación antigua | Invalidar aprobación y congelar controles al guardar | Vincular el consentimiento a las elecciones enviadas |
| Error de archivo podía sustituir la sesión | Respaldo previo y resultado nuevo, adopción solo al finalizar | Conservar recuperación ante fallos y no sobrescribir |
| Omitir podía sugerir un respaldo de todos los orígenes | Aclarar que el respaldo contiene solo la bóveda abierta | Exigir conservar también la copia de origen |

Etiquetas visibles, foco nativo reforzado, botones de al menos 44 px, estado mediante texto además de color, cuadros modales con foco de cancelación y distribución de una columna a menor ancho. El texto de entradas se inserta con textContent, nunca HTML. La prueba de renderizado usa deliberadamente un título con sintaxis HTML y verifica que siga siendo texto.

La captura renderer-edge.png es evidencia de renderizador con IPC simulado, no de una bóveda real ni del funcionamiento nativo de Tauri.
