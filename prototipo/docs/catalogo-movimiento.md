# Catálogo de movimiento de Quimera

En Fases, la actividad en vivo avanza de forma continua a 60 fps vía `lienzoVisible` (con pausa automática fuera de pantalla, oculta o sin foco, y respaldo de un segundo en movimiento reducido) y filas sin animación de entrada. Las filas plegadas se desmontan y cada grupo dibuja hasta 24 marcas recientes. El resumen muestra hasta ocho hechos agrupados, sin animaciones ni acceso al registro técnico. Los archivos de actividad se conservan en disco. La reproducción manual conserva el motor de movimiento; la cabecera muestra únicamente la pastilla de estado y el agente permanece en su línea de información.

Fases, Portada y Hoy comparten `src/lib/ui/estadoColorModelo.ts`: actividad en azul pastel, verificación e integración en verde, atención en ámbar y fallos en rojo. Los cambios de color conservan el movimiento existente del motor; el resumen de hechos no agrega animaciones.

Una **interacción** responde a una acción frecuente, como pulsar un botón, abrir un menú o cambiar de pestaña. Mueve una sola pieza y dura de 220 a 320 ms. Un **momento** marca un cambio de contexto, como abrir un diálogo o desplegar las fases de un proyecto. Parte de un origen visible y solapa la superficie, la cabecera, el contenido y las acciones.

## Tokens y curvas

| Token | Tiempo en pantalla | Uso |
| --- | ---: | --- |
| `pulso` | 240 ms | Al bajar el puntero, el botón parte de escala .97 y recupera su tamaño. |
| `control` | 280 ms | Menús, popovers, segmentados, pestañas y onda de pulsación. Hasta 8 px en menús y 10 px al cambiar de sección. Los menús también usan escala .95. |
| `panel` | 420 ms | Diálogos y paneles desde su borde, de 24 a 32 px y con escala .96 en la caja del diálogo. |
| `momento` | 600 ms para la superficie | FLIP desde un rectángulo. Cuando falta el origen, parte de 32 px y escala .94. |
| `salida` | Hasta 300 ms | Regreso por el mismo camino. Diálogos y menús usan el 65 % de su entrada, redondeado a 10 ms. |
| `confirmar` | 450 ms | El indicador de confirmación escala 1 → 1.2 → .95 → 1. |

`TEMPO` vale 1. Los segundos definidos en el motor corresponden a los tiempos de esta tabla. Los nombres anteriores siguen disponibles como alias. `micro` apunta a `pulso`, `rapido` y `medio` a `control`, `lento` a `panel` y `entrada` a `momento`.

Las entradas frenan con la cuártica `power3.out`. Para desplazar algo que ya estaba a la vista, el motor usa un resorte de amortiguamiento .9 calculado a partir de su respuesta y muestreado en `linear()`, con respaldo `cubic-bezier`. Las salidas aceleran con `power2.in`. El rebote `back.out` se reserva para confirmaciones.

## Coreografía de un momento

| Capa | Comienza | Qué se mueve |
| --- | ---: | --- |
| Superficie | 0 ms | El diálogo crece desde el control que lo abrió. Si hay velo, su opacidad sube con el marco. |
| Barra lateral | 60 ms | Entra 16 px desde el borde con opacidad, cuando la vista tiene barra. |
| Cabecera | 120 ms | El título sube desde su máscara y el subtítulo aparece con opacidad. |
| Contenido y acciones | 180 ms | Las tarjetas aparecen como un solo bloque desde 16 px. Las acciones pasan de escala .96 a 1. |

La secuencia completa puede llegar a 780 ms. Los controles responden desde que aparecen. Si el usuario cierra durante la entrada, la superficie parte de la pose visible y el interior conserva la suya durante la salida. Con movimiento reducido, la superficie y el velo usan un fundido de 120 ms.

## Superficies

### Ilusiones de la figura grande

Las eligió Jared en `docs/propuesta-ilusiones.html`. Viven en `src/lib/modulos/hoy/ilusionesModelo.ts`, conservan el color de cada fase y se dibujan en el mismo lienzo de `FiguraProyecto`.

- **Desde un solo ángulo** (`entra` + `presenta`): los pedazos flotan a distinta distancia y al llegar de frente forman la figura. 2,4 s, `power2.inOut`. Sale una vez al abrir Quimera y una vez por proyecto; en las visitas siguientes queda el armado de 900 ms. Los botones responden desde el principio.
- **Cubos que suben y bajan** (`ilusion="cubos"`): mientras un agente trabaja, una ola de 2,8 s recorre los cubos dentro de la figura.
- **Túnel sin fin** (`ilusion="tunel"`): lo mismo entre las 21:00 y las 6:00. Ciclo de 2,6 s.

Con cubos o túnel no va el número en el centro: la fase se lee en la línea del agente. Sin foco quedan donde iban; con movimiento reducido se ven quietos. No van en figuras de lista ni cuando algo te necesita.

### Proyecto abierto

- **Cabecera y Portada:** `FiguraProyecto` con `cambia` anima solo el lado de la fase que cambió de estado. El texto del estado pasa con `cambio`. Los caminos rojos aparecen únicamente en el foco de Portada.
- **Fases:** la fase elegida entra en un solo bloque, su estado pasa con `cambio` y el subrayado de los paneles usa `segmentado`.
- **Código:** el selector Cambios / Archivos y la fila activa se marcan quietos. Al elegir un archivo con puntero, su contenido se funde en `rapido`; con teclado cambia de inmediato.
- Los botones principales usan `relleno` y los menús `plegable`. Con **Reducir movimiento** todo es inmediato.

| Superficie | Qué explica | Movimiento |
| --- | --- | --- |
| Proyecto | El nombre y la navegación del proyecto permanecen visibles al cambiar entre Portada y Código. | El contenido usa el fundido de sección al abrirse. El subrayado usa FLIP y el panel de la pestaña se desplaza 8 px. |
| Tarea | La fila identifica la tarea que se abrió. | El contenido usa el fundido de sección. Volver enfoca la fila de origen cuando sigue visible. |
| Chat, Fases, Cambios, Diseño y Código | La tarea sigue abierta y cambia su área de trabajo. | Fundido de `control` con 8 px según la dirección de la pestaña. El teclado cambia de inmediato. |
| Diseño dentro del proyecto | El cambio se ve en la propia página, al instante; el panel y la barra no se mueven. El marco del elemento elegido queda quieto y lo sigue si cambia de lugar. | Relleno del motor en los botones y desplegable de `plegable` en «Más estilos» y «Más». Nada más. |
| Plan de fases de la tarea | El plan conserva su contexto al consultar una fase. | Entrada en un solo bloque, 4 px y 220 ms. Con foco visible de teclado es inmediata y con movimiento reducido usa 120 ms de fundido. El botón principal usa el relleno del motor. |
| Fases del proyecto | La tarea se resuelve antes de pintar el plan; con varias tareas se cambia desde el selector compacto de la barra, que recuerda la elección por proyecto durante la sesión. | Conserva la entrada en bloque del plan y el cambio de vista de `usarCambioVista` del motor. No presenta ni anima una lista intermedia; el selector nativo conserva su foco al cambiar de tarea. |
| Revisión de un proyecto nuevo | La especificación y el plan aparecen en el mismo diálogo donde se capturó el pedido. | Cada bloque usa 4 px y 220 ms con el motor de movimiento. El teclado omite la entrada y el movimiento reducido usa 120 ms de fundido. Los detalles usan el desplegable y «Empezar» usa el relleno del botón principal. Los puntos fuera de las fases y los retirados usan `plegable`. |
| Diálogos | La caja pasa al primer plano y el velo señala que el diálogo tiene el foco. | `panel` con entrada de 24 px, escala .96 y velo con opacidad. |
| Menús y popovers | El menú pertenece al control que lo abrió. | `control` con pivote en el botón. Se cierra por el mismo lado. |
| Nota y herramientas de tarea | El panel pertenece al compositor o a las herramientas. | `panel` desde abajo, 24 px para Nota y 32 px para herramientas. |
| Desplegables | El contenido pertenece a la fila y el chevron indica si está abierto. | El espacio se reserva de inmediato. El contenido sube 4 px con opacidad y el chevron gira cuando existe. |
| Segmentados, filtros y «Te necesita» | La selección y las filas que ya estaban a la vista conservan continuidad. | La pastilla y las filas existentes se recolocan con FLIP. Los elementos nuevos entran individualmente cuando ocurre algo. |
| Globito y notificaciones | Cambió un conteo o llegó un aviso. | Pulso corto de escala en el globito. El aviso entra desde su esquina y se retira por la misma trayectoria. |
| Botón principal | El control tiene el puntero o el foco visible y recibió la pulsación. | El relleno barre con `scaleX` y la etiqueta acompaña en 280 ms. Al salir, ambos vuelven en 240 ms desde la pose visible. Al presionar con puntero, el control pasa de escala .97 a 1 y la onda nace bajo el puntero. |
| Confirmación | La fase se autorizó, la nota quedó en cola, el comentario se guardó o se añadió al borrador. | El check hace un rebote de `confirmar` junto al resultado. |
| Avance de fase o tarea | El relleno muestra el avance registrado o las fases activas y verificadas. | `scaleX` desde la izquierda en 600 ms. Cada actualización parte del valor visible en las vistas que muestran progreso. |
| Skills y plugins | La categoría sigue visible al consultar otra fuente o abrir una ficha. | Subrayado FLIP en pestañas, fundido de `control` en el inspector con puntero y entrada agrupada de la portada. Los menús de fila usan el desplegable del motor. |
| Automatizaciones | La fila lleva al horario y al historial. El aviso en la barra confirma que se guardó una programación. | Fundido de `control` en el formulario o el detalle y `confirmar` en el ícono de guardado. El teclado abre el formulario de inmediato. |
| Ajustes | La categoría seleccionada determina qué controles aparecen. | Subrayado FLIP y fundido de `control` con puntero. La búsqueda y el teclado cambian el contenido de inmediato. |
| Cuotas y Consumo | La barra conserva la escala de la cuota o la proporción de llamadas. | Fundido de `control` al seleccionar una cuenta o proveedor con puntero. El relleno de uso reutiliza `progreso` y parte del valor visible. |
| Apps | Las filas se vinculan con sus proyectos y la cabecera conserva el acceso a Nueva app. | Subrayado FLIP en categorías y `pulso` con relleno en Nueva app. |
| Inspector | El modo delimita los archivos o cambios y la selección lleva a sus propiedades. | Pastilla FLIP al cambiar de modo con puntero y fundido de `control` en la ficha. |
| Notas rápidas | La lista queda fija mientras cambia el documento. | Fundido de `control` al elegir con puntero y apertura de `control` en Versiones locales. ⌘N enfoca el editor de inmediato. |
| Navegador | La dirección y las pestañas permanecen arriba. La página ocupa toda la zona inferior. | Subrayado en las pestañas. El WebView toma la geometría del contenido cuando termina el movimiento de la sección. |
| Biblioteca | La lista mantiene su posición al consultar una ficha. | Subrayado FLIP al cambiar de colección y fundido de `control` al elegir un registro con puntero. |
| Reuniones | La reunión seleccionada determina la transcripción y sus hallazgos. | Fundido de `control` al elegir una reunión con puntero y subrayado deslizante entre Transcripción y Puntos extraídos. Abrir o crear un proyecto desde la ficha usa el control secundario. |
| Reportes | La bandeja conserva su posición mientras cambia el reporte. | Fundido de `control` al elegir con puntero y `pulso` con relleno en Nuevo reporte. |
| Tablero | Proyectos › Fases reúne el tablero de fases por proyecto. | Fundido de sección al cambiar con el puntero y subrayado en la pestaña. |
| Actividad | La pastilla indica el tipo de evento visible y los días conservan su orden. | Pastilla FLIP de `control` al filtrar con puntero. |
| Concentración | La sesión sigue en marcha al cambiar de sección. | `Pulso` con relleno en el control del reloj y `confirmar` en el check de fin de sesión. |
| Trabajos y teléfono | La lista queda en su lugar al consultar el trabajo o dispositivo. | Subrayado FLIP en pestañas, fundido de `control` en el detalle y `pulso` con relleno para vincular o crear. Resumen y páginas auxiliares reutilizan la entrada agrupada. |
| Bot Quimera | La conversación seleccionada determina la transcripción. El orbe muestra la actividad real y el dictado responde al micrófono. | Fundido de `control` al elegir con puntero, 4 px y 180 ms en mensajes nuevos, 200 ms de fundido en el orbe, montículo por RMS y recorrido de palabras al recibir el dictado. |
| Coordinador de agentes | La pastilla indica el modo del Bot, el haz refleja el estado del proyecto y el relleno acompaña las acciones disponibles. | Pastilla FLIP y fundido de `control` al cambiar de modo con puntero. Las flechas mueven el foco y el cambio por teclado es inmediato. Las tarjetas reutilizan el haz con desfase por ID. Las explicaciones usan el desplegable y los botones principales habilitados usan el relleno del motor. |
| Terminales | La lista recupera la sesión seleccionada y su proceso activo. | `Pulso` con relleno en Nueva terminal y apertura de `control` en las opciones de sesión. |
| Conocimiento | Memorias, Preguntas y Casos se consultan desde la barra lateral. | Acordeón, fundido de `control` para el detalle y `pulso` con relleno al responder. |
| Cupos, Presupuesto e Integración de fases | Las pestañas de Cuenta y uso o Proyectos conservan el contexto de las reglas y las comprobaciones. | Fundido y 4 px en 220 ms, con el estado, las métricas y el contenido como bloques a 0, 20 y 40 ms. El foco visible del teclado omite la entrada y el movimiento reducido usa un fundido de 120 ms. «Cómo funciona» reutiliza el desplegable. |
| Memorias, Preguntas, Casos, Transcripciones, Reportes, Terminales, Navegador, Notas, Inspector y Apps | El estado, las métricas y el contenido mantienen su jerarquía al abrir cada página. El foco sigue la fila al recorrer las listas con el teclado. | Fundido agrupado de `PaginaHerramienta` con 4 px en 220 ms y 0, 20 y 40 ms entre bloques. Con teclado se omite la entrada y con movimiento reducido se usa un fundido de 120 ms. Las fichas conservan su fundido de `control` al elegir con puntero, las acciones principales usan el relleno del motor y «…» y «Cómo funciona» reutilizan su desplegable. |
| Automatizaciones, Skills y plugins, Trabajos y teléfono, Ajustes, Cuotas, Consumo, Proyectos › Lista y Fases, Conversar, Actividad y Concentración | Las métricas dan contexto antes de la lista y las fichas. Las acciones conservan el origen y la navegación por teclado sigue directa. | Fundido agrupado de `PaginaHerramienta` en los bloques de estado, métricas y contenido. Reutiliza 4 px en 220 ms con 0, 20 y 40 ms entre bloques, omite la entrada con foco visible de teclado y reduce el movimiento a un fundido de 120 ms. Conserva la pastilla de los filtros, los fundidos de ficha, el relleno de acciones, la confirmación de guardado y de sesión completada, las barras de uso y los desplegables donde ya se usan. |

Las portadas cargan por capas. El Lienzo y la paleta de comandos tienen las secuencias propias descritas al final. No hay revelados al hacer scroll, parallax, inclinación ni zoom al pasar el puntero. La navegación con teclado, la escritura y el scroll responden de inmediato. El motor anima `transform` y `opacity` y libera `will-change` al terminar.

## Navegación principal

En el armazón 01c, el área activa, las pestañas internas, Ajustes y el detalle de Conversar reutilizan `usarCambioVista`. El contenido entrante sube 6 px y cruza su opacidad con la imagen fija de la vista anterior en 128 ms. La copia es inerte, se elimina al interrumpir y se omite para vistas largas o con medios embebidos. La nueva vista puede recibir interacción desde que se monta. En movimiento reducido se aplica un fundido de 60 ms. Los párrafos siguientes sobre 280 y 520 ms corresponden al armazón anterior.

| Pieza en 01c | Señal de movimiento |
| --- | --- |
| Fuentes, pestañas y segmentados | La selección viaja con FLIP o subrayado en 128 ms. El fondo de hover funde en 120 ms y la presión reutiliza `pulsacionPrimaria`. |
| Carga localizada | Tras 80 ms, las filas, la cabecera del inspector o las cifras reservan su forma. El brillo usa un recorrido de 1,6 s solo durante la espera. Las primeras ocho filas visibles se presentan separadas por 25 ms. |
| Barra de estado | `contar` interpola actividad y verificaciones durante 140 ms desde el valor que se está mostrando. El texto accesible presenta el dato final de inmediato. |
| Inspector | El panel recorre su propio ancho en 140 ms. El centro adopta su ancho final al inicio y cruza el fundido con el ancho anterior. Las fichas cambian con un fundido de 128 ms. |
| Ajustes | Al abrir una pantalla, el título se arma, la tarjeta se despliega desde su línea media y las filas entran escalonadas, todo en menos de 600 ms. La guía del menú se desliza a la opción elegida. Los caminos llevan un tramo que los recorre solo si la conexión existe; si está cortada, se devuelve. Quietos con movimiento reducido o ventana sin foco. |
| Hoy y agentes | El conteo de decisiones pulsa al cambiar. El punto de trabajo respira en un ciclo de 2,8 s mientras el registro indique actividad. Una fase recién verificada confirma su fila durante 200 ms y FLIP acompaña los cambios visibles de grupo. |
| Menús, hojas y confirmaciones | Los menús usan una escala inicial de .97 en 140 ms, desde el control que los abrió. La hoja de creación usa .97 en 160 ms. La copia y la autorización muestran `rebotarConfirmacion` tras la respuesta satisfactoria. |

- La cabecera de cada grupo permanece en su lugar. Al cambiar de destino con el puntero, el contenido entra por fundido desde 10 px en 280 ms. Con teclado o movimiento reducido, el cambio es inmediato.
- El subrayado terracota se desliza con traslación y escala horizontal al elegir una pestaña con el puntero. Las flechas mueven el foco sin animación. Intro activa la pestaña y las elecciones se recuerdan por sección.
- El subrayado reúne las mediciones de selección y tamaño en un cuadro. El contenido diferido se monta tras el primer cuadro de la cabecera. La portada de Skills conserva su entrada agrupada y Catálogo recibe del motor cada página con sus resúmenes, sin una carga posterior en el WebView. Las alertas de seguridad se integran en los bloques de la página y la ficha abre los hallazgos con el desplegable del motor.
- Los accesos En curso y Terminadas hoy despliegan su sección dentro de Hoy. Actividad se abre desde la cabecera de Hoy y Concentración desde su menú. En Espacio, la barra lateral marca la subvista y la cabecera muestra la ruta.
- En pantallas angostas, la barra se desliza desde su borde en 280 ms. Escape o ⌘⇧S cambian el menú de inmediato. Con movimiento reducido tampoco se desplaza.

## Barra lateral y portadas

- Al plegar o desplegar con puntero, la rejilla adopta el ancho de destino y el motor aplica FLIP de traslación al contenido. Las etiquetas reaparecen juntas con opacidad en `control`. El contenido conserva su escala. Cuando el usuario vuelve a plegar antes de que termine, el motor mide la posición visible y parte de ella.
- La pastilla de selección sigue la fila con FLIP de 520 ms. Con ⌘⇧S, al cambiar de fila con teclado o cuando está activo el movimiento reducido, la barra cambia de inmediato. Las filas no se animan al hacer scroll.
- Los acordeones de Espacio revelan sus hijos como un bloque. La rejilla adopta de inmediato la altura final. Las filas de abajo usan FLIP vertical y el bloque entra con opacidad desde −4 px en 220 ms. Al salir sigue el camino inverso en 160 ms. El chevron gira 90° en 200 ms con `cubic-bezier(.22,1,.36,1)`. Si se invierte el movimiento, ambos parten de su posición visible.
- El color y el fondo de las filas de la barra cambian al pasar el puntero. El teclado y el movimiento reducido aplican los cambios de inmediato. El menú de la barra plegada aparece junto a su ícono.
- La cabecera de Portada entra antes del conjunto de tarjetas. En la primera lectura, las cifras enteras avanzan desde cero hasta su valor real. El número accesible anuncia el valor final desde el principio. Los porcentajes rellenan su pista con `scaleX` desde la izquierda. Con movimiento reducido, el contenido presenta los valores de inmediato y la entrada conserva el fundido de 120 ms.
- Los grupos de listas conservan su rótulo y chevron cuando el conteo es cero. El contenido se despliega con el mecanismo compartido de `details` cuando hay filas.

## Hoy, Lienzo y paleta de comandos

### Barra de avance de Hoy

En Trabajo en curso y Proyectos recientes, cada segmento declara `completada`, `en-curso` o `ninguna`. Integradas y verificadas pulsan su luminosidad en **4 s**, con una capa de `--txt` al 65 % y opacidad de .12 a .85. En curso desplaza rayas diagonales 16 px en **1,8 s**, con opacidad de .55 a 1 y mezclas de `--txt` y `--panel` sobre `--traza-en-curso`. Pendientes, fallidas y descartadas permanecen estáticas.

Cada segmento móvil usa un solo `bucleLineal` del motor sobre `transform` y/o `opacity`. La proporción se actualiza de inmediato, sin animación de entrada o relleno, para que los estados estáticos no se muevan y no se acumulen animaciones por segmento. Los bucles siguen sin foco, incluso con `data-ventana-inactiva`, y solo se pausan cuando `document.hidden` es verdadero; se cancelan al desmontar. Reducir movimiento, tanto en Quimera como en el sistema, cancela los bucles y conserva los colores de los estados.

| Superficie | Qué explica | Movimiento |
| --- | --- | --- |
| Acceso de escritorio | El título orienta y la acción de GitHub queda lista para continuar. El diagrama ilustra cómo convergen los agentes en Quimera. | `momento` solapa la cabecera, las instrucciones y el botón. Los pulsos decorativos recorren un circuito a la vez hacia el centro, con traslación y opacidad en 1,15 s y pausas de 550 ms. El ciclo se pausa con la ventana oculta y se cancela al salir. Con movimiento reducido, el formulario funde en 120 ms y quedan tres circuitos iluminados fijos. |
| Hoy | La fecha y los agentes observados se leen en la cabecera. Te necesita conserva su conteo, En curso muestra salvia para el avance y Terminadas hoy registra las verificaciones del día. | Los tres grupos comparten el FLIP vertical del acordeón. La barra de avance usa los bucles por estado descritos arriba y actualiza las proporciones de inmediato. |
| Hoy · portada, proyectos y cuotas | La portada muestra un solo foco: el proyecto que te necesita en rojo pleno, el que trabaja o el reposo. Su hexágono tiene un lado por fase. Debajo van la lista de proyectos con su hexágono pequeño y las cuotas con una barra por cuenta. «Ver la fase» abre `TarjetaPlanVivo` dentro de Hoy, con los pasos y la pregunta al agente. | `FiguraProyecto` arma sus vigas una vez con `lienzoVisible` y la fase en curso late a 30 cuadros por segundo; queda quieta sin foco, oculta o con movimiento reducido. El título aparece por palabras con `revelarTexto` (500 ms) y el resto del texto y las filas lo siguen con `desde` y `escalonar`; ocurre una vez, no con cada avance. Las barras usan `progreso`. Las figuras pequeñas no se mueven. Sin bordes de luz. |
| Fases · lista y proyecto elegido | A la izquierda, los proyectos con su figura; a la derecha, el elegido con su estado, sus acciones y sus fases. Lo que te necesita va con los caminos rojos de Hoy. | Las filas entran con `desde` y `escalonar`, y la figura se arma una vez. **Al cambiar de estado**, por ejemplo de «te necesita» a «trabajando»: los caminos se recogen hacia la figura (600 ms), el lado de esa fase se separa, cambia de color y encaja (700 ms), el texto nuevo sube con `revelarTexto` y la fila se desliza a su lugar (500 ms). Hacia «te necesita», los caminos crecen desde la figura. Buscar o filtrar no mueve filas. Con movimiento reducido o sin foco, el estado nuevo aparece quieto. |
| Figura de Quimera en toda la app | Toda figura quieta lleva adentro el túnel detenido: la misma figura repetida hacia el centro, con el color de cada fase. Bajo 60 px lleva una sola repetición. Si el centro muestra un número o una letra (`centro`), adentro no va nada. | Lo de adentro aparece cuando la figura terminó de armarse. En la barra lateral y en la de abajo, la figura chica corre el túnel solo si hay alguien trabajando (`viva`); se detiene sin foco, oculta o con movimiento reducido. |
| Barra de abajo | Rombo del motor, quién trabaja y en cuántos proyectos, fases verificadas, costo de hoy y una barra inclinada por cuenta. El motor lleva texto solo cuando falla. | Solo se mueve la figura de quien trabaja. Los números cambian de inmediato. |
| Iconos | `iconosTrazos.ts`: dibujos propios de rectas y esquinas cortadas, con el detalle en un tono más tenue. | Quietos. |
| Hoy al día | Los proyectos recientes y el último cierre se pueden abrir desde el resumen. | Las tarjetas aparecen juntas con el fundido de sección que ya usa Hoy. Nuevo proyecto reutiliza `relleno` y abre el diálogo existente. |
| Casilla de Hoy | La fase quedó autorizada por el motor después de la confirmación. | Escala 1 → .8 → 1.12 → 1 y visto desde −20° en 480 ms. La fila se funde en el mismo intervalo y se retira del grupo al terminar. |
| Selección de la barra lateral | La pastilla sigue el destino seleccionado. | FLIP de 520 ms con un estiramiento vertical a 1.08 y `cubic-bezier(.22,1,.36,1)`. La selección por teclado y con movimiento reducido se actualiza de inmediato. |
| Lienzo de proyectos | La inspección conserva el proyecto como punto de referencia. | Los demás proyectos se funden con escala .96 en 250 ms. El proyecto usa FLIP de 500 ms. Las fases y los agentes parten de escala .5 desde su centro, con resorte de 620 ms y 55 ms entre nodos. Al plegar, las ramas regresan al proyecto antes del FLIP de vuelta. |
| Arrastre en el Lienzo | Las conexiones siguen el proyecto que el usuario está moviendo. | La tarjeta escala a 1.04 al tomarla y se asienta con resorte al soltarla. El fondo y las tarjetas se colocan con `translate3d`. Un único cuadro pendiente consume la muestra más reciente del puntero y cambia el atributo `d` de los trazos existentes. |
| Borde de luz del Lienzo (`HazBorde`, `bordeBrillo`, `BotonBrillo`) | **No usar en pantallas nuevas: decisión de Jared, 2026-12-16.** Se conserva únicamente porque el Lienzo heredado todavía importa `HazBorde`. Lo activo en pantallas en uso se destaca quieto (`--linea2`, fondo sutil y mayor tamaño). | El motor rota un degradado cónico mediante `transform` en WAAPI. La máscara deja visible solo el borde. Ciclos lineales de 5 s para atención, 4 s para actividad y 3 s para bloqueo o error. Las tarjetas tienen un desfase por ID. El giro se pausa fuera del área visible, con la ventana oculta y durante el arrastre. Las verificadas y las tarjetas con movimiento reducido muestran un borde fijo. |
| Paleta de comandos | El buscador aparece primero y conserva su contexto hasta que se ejecuta una acción. Un orbe junto al campo indica si está en reposo, escuchando lo que se escribe o buscando en el catálogo. | Con teclado o puntero, entra desde −10 px y escala .965 en 300 ms con `expo.out` y sale en 160 ms. Los primeros diez resultados suben 6 px con 28 ms de separación. Un único resaltado se desliza entre filas con `seleccion`: 160 ms con flechas y 240 ms con el puntero. Al escribir, el resaltado se coloca de inmediato en el primer resultado. |
| Filas y tarjetas | La superficie responde al puntero sin cambiar el tamaño de la lista. | Fondo de hover fijo y pulso a escala .98 en 160 ms al presionar una fila o tarjeta. |

Las ramas del Lienzo y los primeros resultados de la paleta son cascadas ligadas a una acción. La paleta es la excepción al teclado inmediato: abrirla y moverse con flechas también se anima, porque el foco ya está en el campo desde el primer cuadro. Las portadas siguen agrupando el contenido en capas. En estas vistas, el puntero usa un fundido de 120 ms con movimiento reducido y el teclado cambia de inmediato.

### Rendimiento del Lienzo

La prueba de `lienzoModelo.test.ts` cubre la rejilla con 30 proyectos, ramas en ventanas de varios tamaños, estados, persistencia y actualización de la curva. En Bun, una medición de 1.500 iteraciones generando 30 curvas por iteración dio 0,010 ms en el percentil 95. La medición cubre el cálculo de cadenas.

Para medir el resultado en el WebView de macOS, abre el Lienzo con cerca de 30 proyectos reales y graba una sesión en **Timelines** del inspector de WebKit. Arrastra el fondo, un proyecto en la rejilla y uno desplegado durante unos cinco segundos cada vez. En la pista de cuadros, comprueba que el percentil 95 quede alrededor de 16,7 ms a 60 Hz y localiza cualquier cuadro largo. Durante el arrastre, comprueba que hay un solo callback de cuadro pendiente y que las escrituras son `transform` y `d`. La medición en WebKit queda pendiente.

La acción «Volver a auditar» en Hoy, Lienzo, Fases y la portada de la tarea usa el relleno del motor de botones. El rótulo cambia a «Auditando…» de inmediato y la acción permanece enfocada mientras el motor responde. Los indicadores de avance y el borde de atención del Lienzo conservan su movimiento.

En la hoja de importación, el tramo indeterminado recorre la pista en 1,5 s mientras Git aún no entrega un porcentaje. Con un porcentaje, el motor interpola el ancho visible hasta el valor recibido. Al cambiar de decena, un destello de 450 ms recorre solo el relleno. Con movimiento reducido, el tramo indeterminado queda fijo y el avance determinado se actualiza al recibir el dato. Los orbes del informe y de la lista de fuentes usan el estado de trabajo existente y el lienzo dibuja solo cuando resulta visible.

En Ajustes, API keys reutiliza el fundido de sección y el relleno de «Agregar API key». Las filas muestran el estado del llavero de inmediato y el foco pasa al campo de la llave. El perfil de agente personalizado y las tarifas por modelo reutilizan el desplegable de la aplicación. Nuevo proyecto y Coordinador conservan el movimiento de sus paneles al mostrar los agentes detectados.

## Patrón 74 · Punto activo compartido

`src/lib/ui/PuntoAgente.svelte` usa `bucleLineal` del motor: 2,8 s, escala 1 → 0,84 → 1 y opacidad 1 → 0,54 → 1. `PastillaEstado` lo incluye para toda la familia Activo; también lo consumen sidebar, barra inferior y «En vivo». Pausa al ocultar el documento, se cancela al ocultar la sección o desmontar y respeta movimiento reducido del sistema y de Quimera. En movimiento reducido conserva el punto estático y el nombre del estado.

## Fluidez M6 (60–120 Hz)

Ajustes calibrados para pantallas Apple Silicon manteniendo todas las animaciones sobre `transform`, `opacity` y canvas 2D sin `filter` ni `box-shadow` animados, con pausa automática fuera de pantalla o con `document.hidden` y respeto estricto a **Reducir movimiento**:

- **Curvas del motor (`curvasModelo.ts` / `curvas.ts`)**: se suman `power4.out` (desaceleración quíntica sedosa), `resorte.suave` (amortiguamiento .96 para acordeones y asentamientos sin sobresalto) y `resorte.vivo` (amortiguamiento .84 para subrayados y pastillas segmentadas), muestreadas con `linear(...)` para WAAPI.
- **Esferas / Orbes (`src/lib/ui/orbe/`)**: suben a **60 fps** en actividad y **30 fps** en reposo (`FPS_ORBE / 2`), con tolerancia de cuadro para evitar saltos por redondeo a 60/120 Hz y pausa automática vía `lienzoVisible`. `Orbe.svelte` añade un pulso orgánico con `fotogramas` (`resorte.suave`) al cambiar de estado, un halo radial ligero y respiración sutil en canvas 2D para estados activos, y mayor densidad (`1.15`) cuando `tamano >= 28`. En reposo la figura gira entera en 24 s y sus vigas ruedan hacia el lado siguiente cada 6 s, más lento que al pensar (2,6 s); sin movimiento queda la forma del logo.
- **Barras de carga**: `barridoCarga` (`detalles.ts`) reemplaza los bucles planos en `NuevaTarea.svelte` (junto con `efectoHoja` de 260 ms / `power4.out`) y en el tramo indeterminado de `BarraClonado.svelte` (cuyo destello por decena usa `power4.out` en 520 ms). `CargaEscritorio.svelte` amplía y suaviza el haz del esqueleto con curva sinusoidal y pausa en `document.hidden`. `BarraUso.svelte` conserva `progreso` en 680 ms con `power4.out`.
- **Barras de fase**: `AvanceHoy.svelte` muestrea con coseno continuo tanto la onda diagonal de `en-curso` (1,7 s) como la pulsación de `completada` (4 s), manteniendo `vigilarBrilloHoy`, `bucleLineal`, `colorEstado`, `data-estado` y `data-animacion`. En Portada (`movimientoPortada.ts` y `FasesPortada.svelte`), `avancePortada` sube a 620 ms con `power4.out`, `.avance-fase > span` usa `barridoCarga` pausado cuando cerrada/oculta/`hidden`, `entradaFasePortada` entra desde `y: -6` y `escala: .985` en 280 ms, `hoverFasePortada` desliza `.abrir-fase` desde `x: -4 → 0` en 200 ms y `pulsoFasePortada` respira en opacidad y escala (`.95..1.05`). En Fases se mantiene intacta la regla de no animar filas de actividad en vivo ni el resumen de hechos.
- **Scroll suave (`desplazarModelo.ts` / `desplazar.ts`)**: `use:scrollSuave` suaviza saltos discretos de rueda de ratón (sin interferir con la inercia nativa del trackpad ni zoom) con amortiguamiento exponencial fluido (`-0.0115 * dt`) en modo directo (`Proyecto.svelte`, `Hoy.svelte`, `Principal.svelte`, `ListaFuentes.svelte`, `LineaTiempoTraza.svelte`, `Paleta.svelte`) y delegado (`use:scrollSuave={{ delegar: true }}` en `main#seccion-activa` de `Principal.svelte` para cubrir el resto de vistas desplazables sin tocar terminales ni páginas embebidas), usando el reloj compartido `porCuadro` (cero `requestAnimationFrame` nuevos). `desplazarHacia` reemplaza los `scrollIntoView` abruptos en `Hoy.svelte`, `FasesResumen.svelte`, `LineaTiempoTraza.svelte` y `Paleta.svelte`, con respuesta inmediata bajo `movimientoReducido()`.
- **Cambio de pestaña y sección sin parpadeo**: `PestanasSeccion.svelte` pasa `direccion: (ant, sig) => sentidoPestana(ids, ant, sig)` a `usarCambioVista`, deslizando el contenido entrante con `resorte.suave` (280 ms en pestañas con 20 px, 320 ms en secciones con 14 px) y retirando la copia saliente (`salidaCopia`, 200 ms `power3.out`) en cuanto termina su propia animación para evitar destellos al cancelar WAAPI. `ListaFuentes.svelte` incorpora pastilla deslizante `use:segmentado` para navegación con puntero y `glass.css` añade acabado de vidrio translúcido estático (`backdrop-filter` + `-webkit-backdrop-filter`, reflejo superior y fondo ambiental suave) respetando `prefers-reduced-transparency`, `data-solido` y `data-ventana-inactiva`.

## Opciones avanzadas del motor

Se importan desde `$lib/ui/movimiento`. Las animaciones existentes conservan sus curvas, tiempos y topes.

| Función | Qué permite |
| --- | --- |
| `linea({ repetir, idaYVuelta, libre, alActualizar })` | `pausar`, `continuar`, `reiniciar`, `preparar`, `irA(segundos o '@etiqueta')`, `progreso`, `velocidad`, `etiqueta`, `llamar` y `pasos`. Las posiciones aceptan `<`, `>`, `+=`, `-=` y `@etiqueta+=0.2`. |
| `escalonar: { cada, total, desde, rejilla, eje, curva, semilla }` | Espera desde el inicio, el centro, los extremos, el final, un índice o al azar. El número simple sigue funcionando igual. |
| Curvas | `power1` a `power4`, `sine`, `circ`, `expoPura`, `back`, `elastic` y `bounce`, cada una con `.in`, `.out` e `.inOut`. También `back.out(1.7)`, `elastic.out(1, .3)`, `steps(5)`, `bezier(.2, .8, .2, 1)` y `lineal`. `expo.out` conserva su cuártica histórica. |
| `pasos(el, [{ x, en, curva }])` | Varios pasos en una sola animación, cada tramo con su curva. |
| `revelarTexto`, `dividirTexto`, `mezclarTexto` | Texto por letras, palabras o renglones. El lector de pantalla recibe el texto completo. No usar en textos con enlaces. |
| `dibujar` | Trazos SVG. Usa `stroke-dashoffset`, que el navegador repinta: conviene en trazos sueltos. |
| `recorrer(trazo, { largo, dur, pausa, vuelve })` | Un tramo corto viaja por un camino y se repite. Con `vuelve`, llega hasta esa parte y se devuelve: una conexión cortada. Es para conexiones; nunca alrededor del borde de una tarjeta. |
| `seguirCamino(el, puntos o trazo, { orientar, desde, hasta })` | Lleva un elemento por un camino, girándolo hacia donde va si se pide. |
| `transformarForma(a, b)` | Convierte un polígono en otro. Devuelve los puntos para cada avance; sirve en SVG y en lienzo. |
| `medirCamino`, `avanceEntre` | Las mismas cuentas para dibujar en un lienzo: punto, dirección, pedazo de camino y avance entre dos segundos con una curva del motor. |

`libre: true` quita el tope de duración. Es para escenas; las vistas de Quimera siguen con los tokens de arriba.

## Escena: portafolios y landings

`$lib/ui/movimiento/escena` se importa aparte. **No usar en las vistas de Quimera**, donde sigue vigente la regla de no animar con el scroll ni usar paralaje.

| Función | Efecto |
| --- | --- |
| `vincularScroll` | El scroll mueve una línea de tiempo o una función. |
| `alEntrar`, `desvelar` | Acción al aparecer e imagen que se descubre desde un lado. |
| `paralaje`, `estirarPorVelocidad` | Movimiento a otro ritmo e inclinación según la velocidad. |
| `fondoPorSeccion` | El fondo y la tinta cambian con la sección que entra (`data-fondo`, `data-tinta`). Los fondos son capas que solo cambian de opacidad y las tapadas no se dibujan. La tinta cambia en un gesto corto al cruzar la mitad para no igualar nunca el tono del fondo en reposo. |
| `seccionHorizontal`, `tarjetasApiladas` | Recorrido lateral y tarjetas que se cubren. |
| `viajarDesde` | Una miniatura se convierte en la portada de la página siguiente, sin deformarse. |
| `magnetico`, `inclinar`, `seguirPuntero` | Respuesta al puntero. Solo con ratón. |
| `marquesina` | Banda sin fin que toma la velocidad y la dirección del scroll. |
| `seguidor` | Resorte crítico para perseguir cualquier valor. |

El resorte usa el tiempo real, así que se siente igual a 60 y a 120 Hz. Toda la escena comparte un reloj que se apaga en reposo. La geometría se mide al cambiar de tamaño, no en cada cuadro. Un elemento debe llevar un solo efecto que escriba `transform`; para combinar dos, se anidan. `desvelar` y `viajarDesde` animan `clip-path`, que puede salir del compositor: conviene usarlos de a uno.

La demo está en `tests/design/portafolio.html`. Medición en el navegador integrado (Chromium, 144 Hz, 1280×800), recorriendo la página en 9 s: percentil 95 de 7,6 ms, máximo de 7,8 ms y ningún cuadro sobre 20 ms. Falta medir en WebKit.

### Piezas comunes y barra lateral (encargo 00)
- `ui/pagina/IndicadorDespliegue.svelte`: `a`, rotación 0 → 90°, .18 s, `power3.out`; compartido por Más herramientas, grupos y SeccionPagina. El motor aplica el destino quieto con movimiento reducido.
- `segmentado`: conserva la selección de botones directos y anidados. Recalcula por cuadro tras cambios internos de filas y observa sus medidas; oculta la pastilla si desaparece la selección. No agrega animaciones de apertura ni entradas a las piezas comunes.
