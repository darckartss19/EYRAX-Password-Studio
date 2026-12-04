# Flujo de la bóveda de escritorio

Boceto para Tauri con datos ficticios. El flujo de confirmación usa [el contrato de propuestas](../../../contracts/desktop-proposals.md).

```text
┌ EYRAX · Bóveda bloqueada ───────────────┐
│ Contraseña maestra [                 ]  │
│                     [Desbloquear]       │
└─────────────────────────────────────────┘

┌ EYRAX · Bóveda local ─────── [Bloquear] ┐
│ Personal / Demostración / Pruebas       │
│ Cuenta ficticia                [Abrir]  │
│                                          │
│ [Añadir] [Proponer contraseña] [Auditar] │
└──────────────────────────────────────────┘

┌ Proponer contraseña ────────────────────┐
│ Referencia 1 [Bosque                  ]  │
│ Referencia 2 [Luna                    ]  │
│ Referencia 3 [Río                     ]  │
│                    [Cancelar] [Generar]  │
└──────────────────────────────────────────┘
```

| Estado | Contenido y acción | Criterio |
| --- | --- | --- |
| Bloqueada | Campo de contraseña maestra y acción Desbloquear. | El foco empieza en el campo. Un fallo mantiene cerrada la bóveda y muestra el error junto al campo. |
| Abierta | Lista con la jerarquía visible y acción Bloquear. | Teclado y ratón permiten seleccionar una entrada. Bloquear libera la sesión y sus propuestas. |
| Propuesta | Tres campos con etiquetas visibles. | El error identifica el campo. Cancelar devuelve el foco a la acción que abrió el formulario. |
| Vista previa | Candidato y acciones Descartar y Confirmar cambio externo. | Descartar o cerrar mantiene la contraseña vigente. Confirmar exige una decisión explícita del dueño. |
| Guardado | Estado visible durante la escritura y mensaje de éxito al persistir. | Si falla, conservar la revisión anterior y ofrecer reintento dentro de la sesión. |
| Invitado | Vista del elemento concedido con indicación «Solo lectura». | Los controles de escritura quedan fuera de la vista. Rust valida el permiso al recibir cualquier comando. |

Mantener foco visible, contraste legible y etiquetas con texto. Las acciones frecuentes responden sin animación y el resultado se comunica con texto además de color.
