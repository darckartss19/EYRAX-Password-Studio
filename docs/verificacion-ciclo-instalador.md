# Ciclo instalado A → B → desinstalación — 2026-12-11

T29 verificada en el equipo Windows actual, con producto e identificador de ensayo separados de la aplicación normal. Solo bóveda ficticia y clave pública de prueba. No constituye homologación en máquina limpia ni validación del actualizador gráfico o del canal de producción.

## Preparación y alcance
Se comprobó el marcador owner.json del ensayo ea942f1d569143459ef1becaa5d0c24b, rutas resueltas dentro de work, ausencia de enlaces en los destinos y ausencia de procesos ejecutándose desde la carpeta del ensayo. No se cerró ninguna sesión del usuario. La inscripción HKCU correspondía exactamente a ese directorio y a 0.1.1-test.1. La bóveda se copió fuera de la carpeta de instalación y se reabrió antes de continuar.

## Resultados observados

| Paso | Evidencia |
|---|---|
| A instalada, comprobada antes de actualizar | Versión 0.1.1-test.1; SHA-256 de carga útil 692AF16E9FA406CD6A6D0FB6D698136613AEC37267B11C6E8B00C8F7F6581DEF. |
| Paquete B antes de ejecutarlo | Instalador SHA-256 AF53626AA0FE8DA5FCF96777D75B60F4070E8F38E53496E21AF7582A04E27A96; verificación criptográfica fresca acepta firma y versión test.2 y rechaza un byte alterado. Clave de ensayo, sin Authenticode. |
| Actualización silenciosa B | /S /NS /UPDATE y destino acotado; salida 0. Versión instalada 0.1.1-test.2; SHA-256 F7E4C9675E86CFA8E6EADC34422787D2589752DC36BE4A3F334968B8C69D21FE, coincide con el recibo. Registro HKCU con versión B y destino correcto. |
| Bóveda tras actualizar | Hash idéntico; probe de lectura: revision=0, entries=1, syntheticOnly=true, readable=true. |
| Desinstalación estándar | /S, sin /DELETEAPPDATA. Lanzador con salida 0; se esperaron las condiciones finales del desinstalador, no solo la salida del lanzador. |
| Estado final | Ejecutable y uninstall.exe ausentes; inscripción de desinstalación ausente en vistas HKCU 32/64; cero accesos directos del ensayo y cero procesos de su carpeta. |
| Datos finales | Bóveda original y respaldo externo conservados, ambos con el hash original y reabiertos por el probe. |

SHA-256 de la bóveda ficticia y del respaldo: E321018549A3B468997283916876A67D8DC54397938181265E468D2A882441B9.

Queda Software/eyrax/EYRAX Password Studio Pruebas con la ruta de instalación anterior, según la política NSIS de conservar preferencias cuando no se solicita borrar datos. No se afirma eliminación de todo el registro. No se borró manualmente esta preferencia ni la bóveda.

## Evidencia reproducible conservada
En la carpeta work de la sesión, fuera del repositorio: lifecycle-upgrade-owned-2026-12-11.ps1 y .log, lifecycle-uninstall-owned-2026-12-11.ps1 y .log, lifecycle-final-evidence-2026-12-11.json y installer-lifecycle-session.json. Los controladores validan estado/fase y no se deben repetir sobre una sesión terminal. La bóveda y el respaldo permanecen locales; no se publican en Git.

## Límites y siguientes tareas
T29 se cierra para este ensayo local. T30 permanece abierta: la aparición inicial de accesos directos y de una instancia del ensayo no tiene causa atribuida; esta ejecución no reproduce una instalación inicial limpia. T31–T32 siguen abiertas: canal autenticado real, clave de producción, aprobación gráfica, actualización integrada, fallos y reversión. No se cambió la aplicación normal ni se generó un paquete de producción.