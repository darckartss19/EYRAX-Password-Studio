# Trabajo en EYRAX

Codex coordina e integra; Claude tiene las tareas de tasks/plan-conjunto.md desde el 11 de diciembre de 2026. Ambos usan esta misma carpeta con propiedad exclusiva de archivos, bloqueo de tarea y registros separados. Gemini no tiene tareas activas. No afirmar que Claude recibió instrucciones o trabajó sin confirmación real. Leer CLAUDE.md y el plan conjunto antes de editar. No cambiar rama ni índice concurrentemente; Codex publica cambios seleccionados. Conservar cuotas y no activar gasto adicional. La revisión global se realiza a petición del usuario; cada cambio requiere pruebas propias.

- Usar UI/UX Pro Max para decisiones visuales y Emil Design Engineering para interacción, estados de controles y movimiento accesible.
- Usar Ponytail para escoger el cambio más pequeño que cubra el requisito y preserve los flujos existentes.
- Usar Graphify para explorar y actualizar el mapa de código. Procesar el código localmente con `--code-only` y `GRAPHIFY_BACKEND=none`.
- Usar [ECC](https://github.com/affaan-m/ECC) como formato de trabajo de EYRAX. Aplicar sus flujos `search-first`, `tdd-workflow` y `verification-loop`. Referencia revisada: `d2ef268`.
- Registrar en cada entrega qué se cambió, qué pruebas se ejecutaron y qué queda pendiente. Usar solo datos ficticios en la demo.

## Formato de trabajo ECC

1. **Investigar.** Revisar el mapa, el código y las pruebas existentes. Consultar fuentes oficiales cuando haya que elegir una dependencia, protocolo o integración.
2. **Definir la prueba.** Escribir el resultado observable y el criterio de aceptación. Para regresiones y comportamientos nuevos, reproducir el fallo cuando proceda.
3. **Implementar.** Hacer el cambio mínimo con Ponytail. Para cambios visuales, revisar teclado, foco, contraste y estados con UI/UX Pro Max y Emil.
4. **Verificar.** Compilar, ejecutar formato y análisis estático, correr las pruebas pertinentes, revisar seguridad y examinar el diff. En flujos gráficos, probar la ventana real cuando sea posible. Registrar el resultado de cada comprobación.
5. **Entregar.** Actualizar Graphify si cambian las relaciones del código y dejar los resultados reproducibles junto al entregable.
