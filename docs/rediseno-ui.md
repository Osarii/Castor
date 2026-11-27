# Rediseño visual e interacción de Quimera · ronda 5

Fecha: 2026-11-22. Alcance: app de escritorio Svelte 5 en `prototipo/src`; servicios y estado reales preservados.

## Mapa antiguo → nuevo

| Antes | Nuevo | Dónde |
|---|---|---|
| Islas flotantes a izquierda y arriba | Shell continuo con navegación fija, encabezado del área y centro de trabajo | `App.svelte`, `app.css`, `Barras.svelte`, `IslaTop.svelte` |
| Panel genérico de proyectos | Lista legible de proyectos y tareas con nombres de estado y estado global | `Barras.svelte`, `Lista.svelte`, `IslaTop.svelte` |
| Pantalla Hoy como entrada | Estado vacío guiado de tres pasos; no reemplaza el inicio de sesión de primera vez | `Lista.svelte` |
| Vista de proyecto con márgenes calculados para la barra flotante | Contenido que ocupa el espacio disponible; proyecto/tarea → pestañas | `Proyecto.svelte` |
| Lienzo infinito con fondo de puntos y ancho mínimo artificial | Tablero refluido dentro de la ventana, con tarjeta por tarea, salida, zoom y Git real cuando existe | `TableroProyecto.svelte` |
| Estado y acción de continuación separados | Franja «Siguiente paso» y explicación de gasto de cuota en las acciones de fase | `App.svelte`, `DetalleObjetivo.svelte` |
| Encabezados y controles con tokens visuales heredados | Tokens por rol para fondo/superficies/texto/bordes/acento/estados, claro y oscuro | `app.css` |
| Pestañas técnicas «Chat del agente», «Diseño / Navegador» | Etiquetas cortas: Chat, Fases, Diff, Diseño | `Proyecto.svelte` |
| Iconos con tratamiento variable | Set SVG lineal uniforme existente, normalizado a trazo 1.8 | `Icono.svelte` |
| «Más» con estilos no unificados | Reuniones, Reportes y Biblioteca bajo las superficies y tokens comunes | `app.css` y vistas respectivas |

## Referencias aplicadas

- **Orca:** proyecto expandible → tareas, «+» por proyecto, estados escritos y en vivo, no leídos, paleta ⌘J, pestañas por tarea y diff con comentarios por línea que se convierten en borrador. «Enviar al agente» permanece separado de «Continuar» para no iniciar ni gastar cuota sin decisión explícita.
- **SymVibe:** vista de tablero, resumen de agentes, última salida real, zoom, notas, checklist, kanban y estado Git real del proyecto. No se inventó preview ni un dato de prueba para tarjetas.
- **Reseñas:** se evitó la proliferación de agentes/fases simultáneas por defecto, costo sin advertencia, estado sin palabra, idioma inglés y el lienzo libre que requiere aprender a organizarse. Git sigue siendo de proyecto porque el contrato actual no expone Git por objetivo.
- **Evidencia:** la reseña de SymVibe es mayormente promocional, y los datos de RAM atribuidos a Orca son de una sola fuente. No se copiaron afirmaciones de rendimiento o calidad.

## Interacción y uso

- ⌘J abre salto de tarea; Esc cierra el salto y luego retrocede por el flujo existente.
- En móvil, menú lateral con botón visible y cierre al elegir destino.
- Estados «Te necesita», «Trabajando», «Hecha», «Error», «En reposo» y «Sin leer» tienen texto o etiqueta accesible además de forma/color.
- El recorrido vacío explica proyecto → tarea en pausa → revisión de fases; el formulario de inicio de sesión se conserva y no se reconstruyó como onboarding autenticado.
- El siguiente paso es visible en la vista de tarea, sin estrecharse en columnas.
- Claro/oscuro usa roles CSS. `prefers-reduced-motion` reduce animación y foco tiene contorno contrastante.
- El diff mantiene comentarios locales por línea y «Enviar al agente» abre un borrador; no envía el mensaje ni consume cuota por sí solo.

## Revisiones de diseño aplicadas

Frontend Design: jerarquía basada en trabajo real y frases de acción. Impeccable: modo Operate, estilo de referencia restringido a tipografía/paleta/densidad/movimiento; dirección secuencial y no un disfraz de terminal/tablero infinito. Better Interface y HIG: wayfinding, controles con nombre, status verbal y responsive; foco y AA como requisitos. Apple Motion: cambios cortos, por acción, reducción de movimiento. Web Design Guidelines: revisar markup y estados tras implementar. Auto-crítica final: **la dirección es más clara, pero el área de «Siguiente paso» aún usa reglas basadas en pestaña y no en estado real de cada tarea; no puede nombrar una fase o gasto exacto si el modelo no lo expone**. No se añadió inferencia de negocio al modelo.

## Pendiente y no verificado

- El contrato de objetivos no ofrece una operación/listado por proyecto robusta en todos los orígenes; no se inventó una asociación.
- Git sigue mostrándose en el tablero de proyecto; el contrato no lo separa por agente.
- El encabezado tiene estado global de tareas, pero no una píldora Git global ni preview vivo de navegador; no existe una fuente fiable compartida.
- El indicador en movimiento sigue dependiendo de CSS `gira`; con movimiento reducido se apaga y el nombre de estado permanece.
- No se verificó el flujo con sesión autenticada Supabase. No se ejecutaron misiones ni agentes.
- La geometría se ajustó en CSS para 1440/1100/900/720; no se confirmó visualmente que no haya recortes.
- Los colores se definieron por rol; no se calcularon ratios WCAG finales para cada par de texto/estado en ambos temas.
- Reuniones, Reportes y Biblioteca usan la misma capa de tokens/superficies; una inspección completa de todos sus subflujos queda pendiente.

## Captura y auto-crítica final

`visual.html` contiene una maqueta local marcada «MAQUETA · DATOS DE EJEMPLO»; no se incluye entre los inputs de producción. Se creó por separado y no se basa en las maquetas rechazadas. Se intentó la captura a 1440 px con Playwright, pero el proceso falló por no estar instalado Chromium en la caché. No se generaron capturas 1440/900 y no se vio el diseño renderizado. No se ingresó a Supabase ni se ejecutó una misión real. Impeccable detectó un borde lateral de selección heredado en Reportes; fue reemplazado por contorno y el segundo detector reportó `[]`. El fetch de las reglas web actualizadas falló por DNS/red restringida; se aplicó la guía local. El siguiente paso de tarea sigue condicionado por pestaña y no enumera una fase exacta cuando el estado del modelo no la entrega.
