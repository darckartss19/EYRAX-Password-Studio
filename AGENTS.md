# Trabajo en EYRAX

Codex coordina EYRAX. Desde la instrucción del usuario del 20 de noviembre de 2026, Gemini puede colaborar mediante tareas explícitas y entregables verificables. Codex conserva la integración y verifica sus resultados. No afirmar participación de Gemini hasta comprobar una comunicación y respuesta reales. Evitar cambios concurrentes en los mismos archivos; las primeras tareas de Gemini son revisiones sin editar código.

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
