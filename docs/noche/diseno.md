# Escritorio Quimera · rediseño visual

29 de noviembre de 2026. Implementación sobre la aplicación Svelte 5 existente
en `prototipo/`, conservando la paleta C, el panda y las acciones del compañero.

## Dirección y referencia

Se observaron las cuatro capturas entregadas, especialmente `demo.png`, y se
consultó [deska.dev](https://deska.dev/) mediante búsqueda web. La página expone
la descripción y el contenido textual de su demo, pero no se pudo operar esa
demo renderizada con la herramienta web. No se descargó ni ejecutó su app,
ni se extrajeron código, estilos, recursos, textos o marcas.

Se adoptó la composición: barras independientes por función, riel suspendido,
ventanas con cabeceras compactas y escritorio visible entre grupos. La identidad
sigue siendo Quimera: grafito, rojo, panda de origami, iconos y recursos propios.

## Implementación

- **Shell:** identidad y ruta del proyecto en una cápsula superior izquierda;
  búsqueda, navegador y tema en otra a la derecha. Tareas abiertas en una fila
  desplazable independiente con sus acciones de abrir y cerrar.
- **Rama:** reutiliza la lectura Git que ya hace el tablero, sin lanzar otro
  proceso ni sondear. Su título informa que es la última lectura al abrir el
  proyecto. Sin lectura disponible se muestra la referencia «Base» si existe;
  no se presupone una rama. La información remota depende del servicio existente.
- **Navegación:** riel único de 64 px, iconos mayores e insignias reales. Los
  proyectos, tareas, fijados, ventanas nuevas y filtros permanecen en el panel
  desplegable. El valor inicial es cerrado; se respetan preferencias guardadas.
  Botón de cierre y Escape devuelven el foco. Los diálogos conservan su Escape.
  En ventana angosta la visibilidad depende del menú móvil, evitando un panel
  vacío que intercepte el contenido por una preferencia del escritorio.
- **Dock:** lanzar/recuperar ventanas, asistente al centro, atención y consumo
  en grupos separados. Con menos espacio se disponen en filas y las ventanas
  abiertas se desplazan. Se mantienen organizar, mostrar escritorio y atajos.
  Consumo conserva sus datos y estados «sin dato», nunca porcentajes inventados.
- **Ventanas:** radios de 16–18 px, sombras suaves, foco rojo, estado con icono
  y texto, y fila del agente solo cuando existe. Las cabeceras admiten varias
  filas; no agregan spinners persistentes. Mover, redimensionar, maximizar,
  minimizar, restaurar y conservar borradores siguen usando el modelo existente.
- **Trabajo:** columnas más abiertas, sin cajas alrededor de cada columna;
  tarjetas con títulos y resumen que pueden crecer, proyecto, agente real y
  menú de acciones. Se conservan búsqueda, filtros, selección y teclado.
- **Proyecto/fases:** pestañas más legibles, fases sin altura fija, notas y
  pendientes con la misma superficie. El tablero conserva su tabla semántica,
  progreso real y adaptación a filas en ventanas estrechas.
- **Ajustes y compartidos:** grupos plegables con una superficie por grupo,
  menos cajas interiores, controles de altura mínima, títulos multilínea y
  estados vacíos con más aire. Reuniones, biblioteca, chat y demás paneles
  heredan los tokens compartidos; sus formularios y servicios se conservan.
- **Asistente:** panel de hasta 48 rem abajo al centro, junto al panda del dock.
  Alcance y privacidad quedan en un desplegable. Se muestran estado real,
  propuesta pendiente y acciones ya realizadas por separado. «Detener» cancela
  consulta o acciones pendientes mediante la implementación existente.
- **Actividad:** borde rojo fino y difuso, con 18% en el filo y 12% en la sombra
  interior. Una sola capa sin interacción, sin animar sombras ni blur; solo
  transición de opacidad de 160 ms. Aparece al escribir, consultar o aplicar;
  se apaga al terminar, fallar, cerrar, ocultar o perder foco. Las preferencias
  de movimiento reducido eliminan la transición. El error conserva texto propio.

## Rendimiento y alcance conservado

Sin dependencias, fuentes, imágenes, procesos, sondeos ni temporizadores nuevos.
El asistente sigue importándose al abrirlo. Las tarjetas y campos de lectura son
opacos; el centro de ventana tiene 93% y el árbol 96% de opacidad. El blur de
10 px queda en la capa exterior existente de ventanas, árbol, riel y cápsulas
superiores. El dock usa color sin blur, y los estados dejan de recibir el blur
global que antes coincidía con `.estado`. No se añaden desenfoques anidados.

No se tocaron Rust, servicios reales, autenticación, llaveros, migraciones ni
dependencias. No se agregaron botones decorativos o contenido ficticio.
Terminal integrada e inspector de código siguen pendientes de su propio encargo.
Se preserva la navegación propia de Android; solo hereda tokens compartidos.

## Verificación

Desde `prototipo/`:

- `bun test src`: **449 pruebas, 0 fallos** en 84 archivos.
- `bun run check`: **0 errores y 0 avisos**. Máximo 941 líneas, límite 950.
- `bun run build`: **correcto**.
- `bun run build:movil`: **correcto**.
- `bun scripts/contraste.ts`: **94 pares sólidos, 0 fallos**.
- `git diff --check`: sin errores de espacios.

Las pruebas cubren el ciclo del resplandor (incluye error, cierre, foco y
visibilidad), el menú móvil independiente de la preferencia de escritorio,
contraste compuesto del cristal, alternativas sólidas, ventanas y navegación.
La revisión adicional de código detectó el bloqueo móvil y se corrigió. El
detector mecánico señaló un borde lateral grueso en PanelConsumo; se sustituyó
por el borde uniforme del sistema.

## Lo que no se pudo ver o medir

El inventario de inspección devolvió aplicaciones y navegadores vacíos:
«Sky Computer Use service startup request failed» y «browser access host is
unavailable». Por eso no hay capturas renderizadas del resultado ni se operó
la app nativa. La revisión adicional fue de código, sin evidencia visual.

Pendiente de comprobación en WebKit/Tauri y dispositivos reales: distribución
exacta a 150%, ventanas angostas y alturas pequeñas, ambos temas, fondos
personalizados, lector de pantalla, tacto Android y comportamiento del portal
del asistente. Los contratos CSS y pruebas no certifican esas experiencias.
No se midieron arranque, memoria, tamaño del paquete nativo ni fluidez comparada
en hardware; no se afirma una mejora cuantitativa o ausencia de regresión medida.
No se ejecutaron Playwright, Chromium, Electron, Node ni agentes reales.

Decisiones sin consulta nocturna: conservar la preferencia previa del árbol,
usar la última rama ya leída y reorganizar el dock en filas antes que ocultar
acciones. Estas decisiones se pueden ajustar tras la primera revisión visual.

Documentación vigente actualizada: `docs/diseno/APARIENCIA-DESKA.md`,
`ESCRITORIO-QUIMERA.md` y `ACCESIBILIDAD.md`. Este informe prevalece sobre las
descripciones anteriores de composición y transparencia; `paleta-c.md` conserva
la autoridad sobre los colores de marca y la compatibilidad de preferencias.
