# Fase 8 · Evaluación de Ponytail para interfaz

## Licencia y alcance

Ponytail 5.4.0, de Dietrich Gebert, usa la licencia MIT. Permite usar, adaptar y redistribuir la skill conservando el aviso de copyright y el texto de permiso en las copias o partes sustanciales. Esta evaluación se basa en el commit `c01848810e995f356b91dfcf5d1d24fa8c5dda67` del repositorio oficial. [Licencia](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/LICENSE) · [Versión y manifiesto](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/.codex-plugin/plugin.json)

La skill central es un conjunto de instrucciones para el agente. Le pide leer el flujo y los puntos de uso antes de editar, reutilizar componentes y servicios existentes, considerar funciones nativas y dependencias que el proyecto ya tiene, y escribir el cambio más pequeño que cubra la consigna. Conserva validación, manejo de errores, seguridad y accesibilidad. Pide una comprobación pequeña para lógica no trivial. `lite` señala una opción más simple, `full` aplica las reglas por defecto y `ultra` cuestiona partes de la consigna. El paquete también ofrece revisión del diff, auditoría del repositorio y un flujo hasta PR. La skill por sí sola guía decisiones de implementación y redacción. [Skill](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/skills/ponytail/SKILL.md) · [Comandos](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/README.md#commands)

## Compatibilidad

| Agente | Skill textual y paquete oficial |
| --- | --- |
| Claude Code | Admite `SKILL.md` como skill local. El paquete activa instrucciones mediante hooks y también ofrece una banda de métricas y un tablero en Claude Code. [Skills de Claude Code](https://code.claude.com/docs/en/skills) · [Manifiesto](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/.claude-plugin/plugin.json) |
| Codex | Admite skills independientes y Ponytail publica un manifiesto propio con skills y hooks. La configuración documentada por Ponytail requiere autorizar los hooks en Codex. [Skills de Codex](https://learn.chatgpt.com/docs/build-skills) · [Instalación de Ponytail](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/README.md#install) |
| Antigravity | Su CLI admite `SKILL.md` local y carga las skills del paquete oficial. El adaptador convierte las invocaciones en comandos de skill y carece de los hooks de Ponytail que conservan el nivel. El repositorio ofrece `AGENTS.md` como alternativa de reglas permanentes. [Skills de Antigravity](https://antigravity.google/docs/skills/) · [Adaptador de Antigravity CLI](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/INSTALL.md#antigravity-cli) |

Los manifiestos de Claude Code y Codex apuntan a hooks de inicio de sesión, inicio de subagente y envío de prompt que invocan `node`. Eso impide usar esos hooks bajo la regla del encargo. El texto de la skill puede suministrarse por tarea sin depender de ellos. [Definición de los hooks compartidos](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/hooks/claude-codex-hooks.json)

## Encaje con el Svelte del prototipo

[`AjusteProximoIntento.svelte`](../src/lib/modulos/persistente/AjusteProximoIntento.svelte) ya comparte el formulario entre [Proyecto](../src/lib/modulos/proyecto/Proyecto.svelte), [el resumen de fases](../src/lib/modulos/persistente/FasesResumen.svelte) y [el reintento](../src/lib/modulos/persistente/ReintentarFase.svelte). El formulario usa el [servicio de objetivos](../src/lib/servicios/objetivos.ts) y las transiciones existentes. Es un buen caso para aplicar la regla de reutilización. Una mejora del formulario puede hacerse una sola vez en el componente compartido y conservar los estados de error y de envío de los tres puntos de entrada.

La mayor parte de la pauta coincide con las reglas que ya recibe el implementador. El valor por comprobar es si la instrucción adicional evita duplicaciones o dependencias en fases donde hay varias soluciones plausibles. Aplicaría `full` solo a tareas Svelte acotadas y mantendría los criterios de aceptación y accesibilidad del encargo.

## Medición local

La tarea fue añadir debajo del campo de alcance un contador de rutas nuevas que se actualizara al escribir, quedara vacío con cero rutas, usara singular o plural y anunciara el cambio sin mover el foco. El contador y el envío debían compartir el cálculo de rutas, conservando el comportamiento del formulario. La base fue el componente de 72 líneas en `a29e21fc`.

Ejecuté dos sesiones nuevas de Antigravity CLI 1.5.30 con el modelo `gemini-4-neon-low`, desde carpetas temporales, con `--mode plan --disable-slash-commands --output-format stream-json`. Cada sesión recibió la misma consigna y el componente completo, con una respuesta de un turno y sin llamadas a herramientas. En la segunda antepuse el `SKILL.md` oficial como texto en modo `full`. Las dos versiones generadas quedaron en `/tmp`. Conté líneas físicas, incluidas las vacías, dentro del bloque Svelte devuelto. Los tokens son los del evento final `result.usage` de cada sesión. [Salida estructurada de Antigravity CLI](https://antigravity.google/docs/cli/headless/#output-formats)

| Métrica | Sin skill | Con skill | Diferencia |
| --- | ---: | ---: | ---: |
| Líneas finales del componente | 77 | 78 | +1 |
| Líneas añadidas / eliminadas frente a la base | 6 / 1 | 7 / 1 | +1 / 0 |
| Tokens de entrada | 10 170 | 11 010 | +840 (+8,3 %) |
| Tokens de salida | 2 373 | 2 676 | +303 (+12,8 %) |
| Tokens leídos de caché | 0 | 0 | 0 |
| Tokens totales | 12 543 | 13 686 | +1 143 (+9,1 %) |

Las dos variantes eligieron un valor reactivo `$derived` que comparten el contador y el envío. La línea adicional del diff con Ponytail fue una línea en blanco. La base y ambas variantes compilaron con `svelte/compiler` mediante Bun, con cero advertencias. En ambas salidas la región viva se inserta junto con el primer conteo. La revisión del código deja abierto si un lector de pantalla anunciaría el paso de cero a una ruta. MDN recomienda que la región exista vacía antes de actualizar su contenido. Este ensayo midió un solo par de respuestas, sin ejecutar el flujo integrado ni probarlo con lector de pantalla. [Guía de regiones vivas de MDN](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Guides/Live_regions#live_regions)

Los primeros intentos de Antigravity con el modelo predeterminado agotaron el tiempo y quedaron fuera de la tabla. Claude Code en configuración aislada devolvió un error de autenticación. La prueba local cubrió la aplicación del texto en Antigravity. La compatibilidad del paquete y el descubrimiento nativo de la skill se evaluaron con documentación y manifiestos.

El ensayo del autor usó Claude Code con Opus 5.5. Reporta reducciones agregadas del 53 % en líneas y del 45 % en tokens de salida para Ponytail 5 frente a su control. En su tarea de selector de fecha, la mediana bajó de 335 a 10 líneas al reutilizar el control existente con el selector nativo. Es una referencia externa. El selector se evaluó por tamaño, sin las comprobaciones ocultas reservadas para otras tareas del ensayo. [Método y resultados del autor](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/benchmarks/results/2026-10-07-agentic.md)

## Recomendación

Mantener Ponytail fuera de la configuración predeterminada del implementador. En esta tarea, la skill añadió un 9,1 % de tokens totales y produjo prácticamente el mismo cambio. Vale la pena probar el texto por tarea en una fase Svelte con más margen de reutilización, por ejemplo, cuando una función nativa o un componente existente pueda reemplazar una implementación a medida. Antes de adoptarla, repetir varios pares por tarea con el mismo modelo y comprobar los criterios funcionales y de accesibilidad de cada solución.

## Anti-regresión

El cambio versionable de esta fase es este Markdown. El último registro de la rama, `a29e21fc`, informa estos conteos históricos de aprobación/fallo.

| Conjunto | Último registro |
| --- | ---: |
| `bun test` | 1242 / 12 |
| `svelte-check` | 0 / 0 |
| `cargo test` en `fiber-rs` | 871 / 3 |
| `cargo test` en `src-tauri` | 270 / 1 |

Los conteos antes y después de esta fase quedan pendientes de la suite completa externa. Los fallos del registro previo se consignaron allí como preexistentes.
