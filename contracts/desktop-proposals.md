# Contrato de propuesta para Tauri · borrador

El núcleo retiene la bóveda abierta y las propuestas en memoria. El WebView no recibe claves maestras persistidas ni un identificador que pueda reutilizar después de bloquear. Los comandos futuros se limitan a la ventana principal y se validan en Rust.

| Comando | Solicitud | Resultado |
| --- | --- | --- |
| `propose_password` | Elemento seleccionado, revisión visible y tres referencias | ID opaco de propuesta, candidato para vista previa y revisión base |
| `discard_proposal` | ID de propuesta | Confirmación de descarte. Repetir es seguro. |
| `confirm_password_change` | ID de propuesta y confirmación explícita posterior al cambio externo | Nueva revisión persistida, conflicto o fallo recuperable |
| `lock_vault` | Sin datos sensibles | Sesión cerrada y propuestas liberadas |

La confirmación de producto persiste el cambio en una transacción. Si falla, muestra error y conserva la revisión anterior. El ID de propuesta se vincula al elemento, la sesión, el propietario y la revisión. Bloqueo, descarte o revisión obsoleta invalidan la autorización. El invitado no puede generar ni aplicar propuestas para recursos compartidos. La UI evita persistir el candidato, las referencias y los secretos en estado global, almacenamiento web o registros. La CLI de fase 1 confirma en memoria y publica una instantánea aparte.
