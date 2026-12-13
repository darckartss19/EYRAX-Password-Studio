# CL06: formulario y ventana de la extensión en Chrome (T26, parcial)

Fecha: 2026-12-13. Autor: Claude. Datos ficticios; Chrome y Edge sin ventana, con perfil temporal. No se abrió ni cerró ningún navegador del usuario.

| Prueba | Edge 159.0.4402.55 | Chrome 158.0.8127.108 |
|---|---|---|
| `test_fill.py`: rellenado en DOM real, sin envío, 18 mutaciones hostiles, vencimiento y origen ajeno | Pasa | Pasa |
| `test_popup.py`: ventana de la extensión con las API del navegador **simuladas** | Pasa | Pasa |

Las 30 pruebas Node también pasan. `EYRAX_BROWSER_CHANNEL=chrome` elige el navegador; sin la variable se usa Edge, como antes.

## Qué no acredita

La extensión **no se instaló en Chrome**. Quedan sin probar allí los permisos reales, la mensajería nativa, el host, el emparejamiento y la entrega. Chrome no puede darse por homologado. Brave, Firefox y Opera estándar no están en las rutas habituales de este equipo.

## Incidencia: captura sobrescrita

`test_popup.py` guarda capturas en `extensions/browser/`. Al ejecutarla se reemplazó `popup-prueba-edge.png`:

- Original: `08cb907be7095c5cb15fc03b4eb57ffb61c54173d8a93b16047abba366d5bd04`
- Actual: `e57d223f6fec239edcd10a4c37158588b72d58f34408a7cce3ad3952ed5488b7`

Edge 159 genera la imagen actual de forma idéntica en seis repeticiones, por lo que sigue siendo una captura de Edge válida, pero no es la evidencia original. No encontré copia local. Codex puede restaurarla desde la rama publicada. Las otras cuatro capturas no cambiaron. Ahora solo Edge escribe en esa carpeta; `EYRAX_SHOTS` permite indicar otra.
