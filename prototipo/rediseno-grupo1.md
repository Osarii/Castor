# Rediseño de Proyectos, Trabajo, Terminales y Cerebro

El modo Operate guía las cuatro vistas. Las cabeceras identifican dónde se está, las barras reúnen acciones relacionadas y los estados indican qué pasa y cómo seguir. Los paneles de trabajo tienen superficies opacas, separadores y los mismos tokens de texto, selección y foco.

| Vista | Antes | Después |
| --- | --- | --- |
| Proyectos | El árbol desplazaba todo junto. El tablero compartía espacio con notas y pendientes abiertos. | La cabecera, los filtros y el acceso a la siguiente tarea quedan alrededor de un árbol desplazable. En el tablero primero se ven las tareas, con «Nueva tarea» arriba. La preparación mantiene visible su estado y despliega comandos y aprobación al abrirla. Las notas y los pendientes se abren juntos debajo. Código y Terminal quedan en la barra de herramientas. |
| Trabajo | La bandeja usaba columnas de tarjetas altas. El detalle persistente mostraba controles de administración y evidencia al lado de las acciones de la fase. | La bandeja usa filas por estado con las situaciones que requieren atención primero. La búsqueda y el filtro quedan sobre la lista. El detalle identifica el objetivo, muestra sus avisos y da prioridad al plan de fases. Dentro de una fase, las acciones y la actividad preceden a las condiciones, intentos y evidencias. Permisos, administración, proveedores y memoria quedan disponibles bajo demanda. |
| Terminales | El formulario dependía de cómo envolvían los campos. La sesión mostraba la ruta en una línea truncada. | El formulario sigue el orden proyecto, proveedor y perfil, seguido de «Abrir terminal». El perfil aparece cuando corresponde. Una vez abierta, la consola ocupa el área de trabajo y la ruta completa, el CLI y la ayuda se consultan desde el estado de la sesión. |
| Cerebro | Las herramientas aparecían en una sola secuencia, con ruta e instrucciones siempre visibles. | El proyecto queda arriba. Preguntas pendientes abre el recorrido, seguido por Memoria y Directorio, luego Impacto y Seguridad. Cupos y Gasto tienen alcance de equipo. La ruta y las instrucciones se consultan bajo demanda. Veredicto conserva el contexto de la fase que se va a integrar y reúne sus acciones al final del informe. |

El arranque usa el brief y el código como insumos del init estructurado. El trabajo de diseño cambia la jerarquía dentro del sistema visual existente. En ventanas estrechas, las barras envuelven los controles, el trabajo persistente apila el detalle y las comparaciones, y los títulos y rutas admiten saltos de línea. Las acciones desplegables usan los controles nativos del navegador.

## Alcance visual

El sandbox bloqueó la escritura de Playwright CLI en su caché y la escucha del servidor local. Chromium disponible también se cerró al lanzarlo directamente. Queda pendiente revisar las cuatro vistas en claro y oscuro, a 360 px y en ancho de escritorio, y comprobar foco, tacto y sesiones con datos del motor en esas configuraciones.
