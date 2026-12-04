# Entrega al formulario v1 — extensión v0.6.0

Estado al 21 de noviembre: collection.mjs conecta la recogida nativa aprobada con delivery.mjs/forms.mjs. La ventana persistente conserva el contexto original del ticket, no permite reemplazarlo por una revisión nueva y ofrece Recoger y rellenar. Revalida documento/formulario antes y después de recoger, pide foco en la ventana original y vuelve a comprobar documento, foco y estructura al entregar. El módulo de escritura no envía el formulario.

Probado con DOM real y con Session aprobada/TLS/host EXE reales mediante APIs de navegador adaptadas. No equivale a una extensión instalada con permisos reales en Opera/GX. Las verificaciones de foco/visibilidad son instantáneas; no garantizan foco continuo durante toda la operación. Los apartados de verificación de 2026-11-19 conservan evidencia histórica de la primitiva.
## Comportamiento

`inspectLogin` revalida origen, pestaña, ventana y documento, y ejecuta la inspección en mundo ISOLATED dirigida a `documentIds`. Devuelve únicamente índices de formulario/campos, acción y método. No devuelve valores de campos.

`fillLogin` se debe llamar solo con la credencial aprobada por el escritorio autenticado. Revalida de nuevo y dirige la escritura al mismo documento. La función inyectada, autocontenida, vuelve a comprobar origen HTTPS, marco principal, plazo y estructura antes de escribir. Devuelve solo éxito; no envía el formulario, enfoca elementos, usa clipboard ni registra secretos. Limpia usuario y contraseña del objeto recibido en un finally. Esto reduce referencias; JavaScript, su serialización IPC y el DOM no garantizan borrado físico de memoria.

El formulario soportado inicialmente debe ser único, POST al mismo origen, con un campo texto/email `autocomplete=username` y una contraseña `autocomplete=current-password`. No se admiten campos nuevos de contraseña ni múltiples contraseñas, ausencia de usuario, marcos secundarios o Shadow DOM. Ningún campo puede tener valor previo, estar deshabilitado, ser readonly/inert, estar oculto, fuera del viewport o cubierto en el punto de comprobación. No se sobreescriben datos introducidos por el usuario. Los overrides `formaction`/`formmethod` se rechazan. Antes de escribir se exige que la firma de índices/acción/método siga coincidiendo con la revisada.

Se asignan ambos valores mediante el setter nativo antes de emitir input/change. Una página del origen autorizado puede leer los datos una vez entregados o reaccionar a esos eventos: no existe protección frente a scripts maliciosos dentro del propio sitio autorizado. Las comprobaciones de visibilidad son instantáneas, no una certificación visual continua. Un error de transporte tras la escritura puede dejar un resultado incierto; no se debe interpretar como prueba de que los campos permanecieron vacíos.

## Verificación efectuada · 2026-11-19

- 12 pruebas Node correctas: contexto y diagnóstico existentes, más tres de entrega. Cubren destino documentIds/ISOLATED, ausencia de secretos en respuesta, navegación que evita inyección, limpieza del objeto, inspección ambigua y rechazo de escritura. Las APIs de extensión están simuladas.
- `test_fill.py` correcto con DOM real de Edge y páginas HTTPS interceptadas en el entorno de pruebas, sin conexión a sitios externos. Verifica asignación de credenciales ficticias, cero submissions, rechazo de sobrescritura y 15 mutaciones adversas: acción externa, GET, new-password, ocultación, disabled, readonly, opacidad, escala cero, fuera de pantalla, overlay, valor previo, usuario ausente, contraseña duplicada, formulario duplicado y override de destino. Verifica también plazo vencido y origen distinto.
- La regresión del popup con APIs simuladas se ejecuta por separado. No demuestra carga real de extensión, permisos concedidos, selector de documento del navegador o canal de bóveda.
- `node --check forms.mjs` correcto. Cobertura nueva de DOM no medida; no se repitieron pruebas Rust por este cambio exclusivamente JavaScript/Python.

```powershell
node --test context.test.mjs native.test.mjs delivery.test.mjs
node --check forms.mjs
python test_fill.py
python test_popup.py
```

Los scripts Python requieren Playwright y Edge. No reutilizan perfiles personales y no contienen credenciales reales. La función de escritura todavía no es accesible por mensajes de páginas web.
