# QA final de Quimera

Recorrido de la sesión abierta mediante el MCP de Quimera, en modo de observación.

| Punto | Resultado | Detalle |
| --- | --- | --- |
| 1. Arranque | OK | La primera lectura de la app abierta mostró el título Quimera, texto de Trabajo y 62 elementos en el árbol de interfaz. |
| 2. Proyectos | OK | Proyectos mostró cinco entradas. Seleccioné una por una hackathon nasa, Tienda estilo Bershka, Panaderia Andy, Ronda 4 y Empanadas. |
| 2. Tareas | Error QA-04 | Los cinco proyectos mostraron «0 tareas»; «Todas» marcó 0 y Trabajo mostró «No hay tareas». Tablero también mostró 0 en todos sus estados. |
| 3. Cerebro | OK al abrir; veredicto no probado | Añadir panel → Cerebro → Impacto mostró la comprobación desactivada y ofreció «Analizar cambios locales» y «Activar comprobación». No apareció un veredicto en la vista. |
| 3. Skills y plugins | OK | Añadir panel → Skills y plugins → Catálogo completo. Seleccioné Todos, Skills, Agentes, Comandos, MCPs, Plugins, Ajustes, Hooks, Mods, Bucles y Sandbox; todos mostraron resultados. |
| 3. Rankings | OK | Skills y plugins → Rankings. Top del día, Top de la semana, En subida y Más instalados mostraron respectivamente 10, 10, 8 y 10 entradas. |
| 3. Biblioteca | OK | Vistas → Biblioteca mostró el buscador y el estado «La biblioteca está vacía». |
| 4. Agentes y cuentas | OK con inconsistencia de texto | Ajustes → Agentes y ejecución. Claude indica `claude setup-token` y «El llavero está bloqueado». El interruptor «Permitir que Claude use el llavero» no aparece. Codex muestra «Sesión iniciada» y Gravity «No se puede comprobar». |
| 5. Atajos y vistas | OK | Meta+k abrió «Buscar o ejecutar» y Escape lo cerró. Abrí Tablero, Reuniones y Reportes, y volví a Trabajo. |
| 5. Internet | OK | Barra inferior → Navegador mostró «Explora Internet» y el campo de búsqueda. Pulsé «Pestañas», cambió a «Expandir pestañas» y cerré el panel. |
| 5. Diseño | Error de descubribilidad | No encontré una entrada Diseño en Vistas ni en Añadir panel. Meta+k → buscar «Diseño» ofreció únicamente «Buscar en navegador: Diseño». |
| 6. Textos y controles | Error de etiquetado; revisión visual parcial | La interfaz principal usa español. El catálogo incluye descripciones en inglés y algunas terminan en «…». En Trabajo el árbol identifica un botón solo como «◢»; en Ajustes devuelve «on» para un interruptor y nombres vacíos para varios campos con texto cercano. |

## Errores nuevos

- Ajustes → Agentes y ejecución conserva una referencia a un «ajuste de acceso al llavero» en los permisos de tareas, aunque el interruptor pedido ya no aparece y Cuentas de Claude indica que el llavero está bloqueado.
- No se encontró cómo abrir Diseño por las rutas indicadas arriba.
- Hay controles con etiquetas ambiguas o vacías en el árbol del MCP. El botón «◢» se reproduce en Trabajo.

## No probado

- Veredicto de Impacto: requiere acción real («Analizar cambios locales»).
- Diseño: no se encontró una pestaña o panel accesible durante el recorrido.
- Recortes visuales, alineación y etiquetas gráficas: las lecturas de texto y controles no permiten verificarlos por completo.
- Arranque en frío, navegación web, envío, creación, aprobación, instalación, inicio o cierre de sesión, cambios de ajustes y ejecución de agentes: no probados en la sesión real.

## Conclusiones de la revisión (2 de diciembre de 2026)

- **QA-04 («0 tareas»): no es un fallo del producto.** Las tareas se derivan de los chats de cada proyecto, que viven en `localStorage` del webview, más los objetivos de la carpeta de datos. La app de QA corre en el origen de desarrollo (`127.0.0.1:5199`) y con una carpeta de datos nueva: no hay chats ni objetivos y por eso muestra 0. Queda como limitación de diseño: una tarea creada fuera de ese navegador (por ejemplo por el MCP) no aparece en la lista sin su chat local.
- **QA-09 (el icono del bot «reinicia la sesión»): artefacto del modo desarrollo.** Vite registró «optimized dependencies changed. reloading» al abrir el asistente por primera vez (`@tauri-apps/api/event`). En la versión compilada no ocurre. Se añadió esa dependencia a `optimizeDeps.include` en `vite.config.ts`.
- **Texto residual del llavero: corregido.** Los avisos de permisos decían que con sesión en el llavero Claude trabaja «sin el bloqueo privado». Ya no es cierto (el llavero siempre está bloqueado para Claude). Texto y prueba actualizados.
- **Botón «◢»: no es un error.** Ya tiene `aria-label`; el puente de pruebas muestra el texto visible antes que la etiqueta.
- **Diseño no aparece en Vistas ni en Añadir panel:** pendiente de confirmar con la Persona B (la lista de Yubran incluye «eliminación del navegador»).
- **Controles con nombre vacío en Ajustes** (varios campos y un interruptor que devuelve «on»): hallazgo menor de accesibilidad, pendiente.
