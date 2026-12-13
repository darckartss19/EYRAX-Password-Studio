# Plan de trabajo de EYRAX

Codex es responsable de todas las entregas del proyecto.

| Responsable | Entregable | Criterio |
| --- | --- | --- |
| ChatGPT · realizado | Núcleo local, demo, ADRs, amenazas, contratos y pruebas | Ver resultados de fase 1. |
| Codex · diseño documentado | [Flujo de escritorio](../apps/desktop/design/flujo.md) | Implementación y verificación de la interfaz Tauri pendientes. |
| Codex · plan documentado | [Matriz Opera y Opera GX](../extensions/browser/test-plan.md) | Ejecución pendiente de la extensión y del host nativo. |
| ChatGPT · pendiente | CRUD, SQLite y puente Tauri | Revisar primero el contrato de UI. Probar migraciones, transacciones, bloqueo y comandos de alcance limitado. |
| ChatGPT · pendiente | Diseño e implementación de sync, respaldo y compartición | Cerrar diseño de claves y validar conflictos, aislamiento y recuperación antes del piloto. |
| Codex · pendiente | Revisión de código y pruebas | Revisar el cambio después de implementarlo y reportar archivo, evidencia y criterio de aceptación afectado. |

Cada cambio entrega rutas acotadas, pasos reproducibles y casos pendientes. Cambios de contrato incluyen un ADR. ChatGPT revisa e integra y repite las pruebas. No hubo conexión ni ejecución de Gemini en esta fase.
