# Creación y reapertura de bóvedas · 3 de diciembre de 2026

## Resultado

El usuario confirmó que había usado una frase corta o visto el error de límites. El motor rechazaba esa frase sin crear el archivo; la interfaz anterior no explicaba el requisito antes del selector. Con una frase ficticia válida se comprobó que el ejecutable anterior sí podía crear y reabrir un archivo.

| Antes | Después | Motivo |
|---|---|---|
| Error genérico después de intentar crear | Aviso junto al campo y foco en la frase, antes del selector | Explicar por qué no se crea el archivo |
| Sin ruta de creación visible | Ruta completa tras crear o abrir | Permitir localizar el archivo correcto |
| Creación sin comprobación inmediata de reapertura | Se cierra y reabre el archivo recién creado antes de confirmar éxito | Verificar persistencia y descifrado |

Se conservan los límites del motor: entre 16 y 1024 **bytes UTF-8**, no caracteres. La ayuda recomienda una frase larga de varias palabras. No se redujo el requisito de seguridad. Cancelar el selector no informa de una creación exitosa. Los destinos existentes siguen protegidos contra sobrescritura.

## Pruebas efectivamente realizadas

- Rust Tauri: **23 aprobadas**, ninguna fallida, 16,47 s en la ejecución final.
- Validación de interfaz: **4 aprobadas**, incluidas fronteras UTF-8 y tipos inválidos. Comprobación de sintaxis JavaScript aprobada.
- Puente móvil Rust: **4 aprobadas**, 15,80 s. Incluye frase corta sin archivo, creación cifrada, clave incorrecta, reapertura y protección de un destino existente.
- Análisis estático Rust y formato aprobados.
- Empaquetador GNU ejecutado con validación del manifiesto Windows y su contexto de activación.
- Ventana real del ejecutable corregido: frase corta rechazada con aviso junto al campo; con frase pública ficticia apareció «Bóveda creada y verificada» con ruta. Tras bloquear y seleccionar ese mismo archivo, apareció «Bóveda abierta» y cero credenciales. Aplicación de prueba cerrada al terminar.

El archivo observado fue `work/vault-create-ui-d5b0ec0ed7ba457692f0420798cce765/boveda.eyrax`, de 179 bytes, con cabecera EYRAX01. Los detalles y hash están en `work/vault-create-fixed-gui-result.json`, fuera del repositorio. La ruta inicialmente preparada en `vault-create-gui-session.json` no fue la finalmente elegida en el selector; este informe usa la ruta realmente observada. No se guardaron capturas como entregables.

Una primera ejecución de pruebas Rust falló por una expectativa incorrecta del test nuevo sobre la respuesta de una sesión bloqueada. Se corrigió la expectativa; se conservaron el registro inicial y los registros finales. No se omitió la prueba.

## Dependencias

La comprobación actualizada detectó RUSTSEC-2026-0594 en cookie 0.18.2. Se actualizó a 0.18.3; el aviso excluye Windows, pero afecta el árbol multiplataforma. También se sustituyó pin-project-lite 0.2.17 retirado por 0.2.19. La auditoría final de Cargo devolvió cero vulnerabilidades y conserva tres avisos informativos sobre chrono, proc-macro-error y glib. Base local de avisos: 7a3b44c6877a878e00632e8177af5636e07403ee.

## Evidencia local

Los registros están en la carpeta `work` de esta tarea: `vault-create-tauri-security-tests.log`, `vault-create-ui-validation-final.log`, `vault-create-mobile-tests.log`, `vault-create-security-clippy.log`, `vault-create-fixed-build.log`, `vault-create-final-manifest.json` y `vault-create-audit-fixed.json`. El ejecutable probado tiene SHA-256 `95486129C96B00B3860178A3840C2ED43EBA66C98D76D7A2435D754081DFC9E8`.

## Alcance pendiente

Es una beta experimental GNU para datos ficticios. Esta entrega no certifica la beta completa ni sustituye una auditoría criptográfica independiente. Android tiene comprobaciones del motor móvil en este hito; no se recompiló su APK ni se repitió ahora su interfaz o una prueba en teléfono físico. Sus verificaciones anteriores se documentan por separado. No se usó Gemini.
