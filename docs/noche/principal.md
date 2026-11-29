# Pulido de la interfaz principal

29 de noviembre de 2026. Trabajo sobre el escritorio existente de `prototipo/`.
Se mantiene Grafito y rojo, los tokens de `app.css`, los recursos propios y las
funciones del diseño del compañero. No había cambios locales al comenzar.

## Causas verificadas y cambios

- **Panda:** `EntradaAsistente.svelte` sustituía el dibujo por `usuario` cuando
  `quimera-panda-v1.oculto` estaba activo. Ahora conserva el origami original,
  de 4,5 rem, en una cápsula con nombre, estado y entrada. La preferencia guardada
  se interpreta como modo compacto (3,25 rem), sin avisos espontáneos; Ajustes
  explica ese comportamiento. No se borra ni reescribe la preferencia al arrancar.
  La entrada abre el asistente con el borrador: **no envía una consulta**.
  La consulta y la confirmación de propuestas siguen en el formulario existente.
- **Disposición inferior:** se elimina el centro absoluto y la reserva de
  `18rem`. `Ventana` pasa el contenido del asistente a `BarraEscritorio`, que
  distribuye lanzador, panda y atención en la misma cuadrícula. A 68 rem pasa a
  dos filas; a 38 rem, a una columna. Los umbrales crecen con el texto al 150 %.
  El dock tiene desplazamiento vertical en ventanas bajas, hasta el 42 % del alto,
  para conservar área de trabajo y acceso a todos sus controles.
- **Atención y cuotas:** bloque único con filas para avisos, uso y actividad.
  `UsoIa` tenía alto fijo, contenido sin salto y `flex:none`: podía exceder el
  máximo del padre. Ahora adapta altura y envuelve los indicadores sin ocultar
  porcentajes. Los datos ausentes siguen siendo «—», nunca cero inventado.
  El supuesto botón suelto de recarga era un icono estático `girando` junto al
  contador de trabajo; ahora muestra actividad con su texto. Actualizar cuotas
  continúa siendo una acción real dentro del detalle de uso de IA.
- **Herramientas:** un solo «Añadir panel», y accesos rotulados a terminal,
  navegador, inspector y notas. Nueva ventana de trabajo pasa al menú, conservando
  el límite de cuatro y el atajo existente. Organizar y mostrar escritorio usan
  dibujos diferentes. El menú usa el `Portal` existente para escapar del scroll;
  conserva flechas, Inicio/Fin, Tab, Escape y devolución del foco.
- **Iconos:** `portatil`, `monitor` y `panel` apuntaban todos a `PanelLeft`;
  `chat` apuntaba a una brújula. Se corrige el mapa con la biblioteca ya instalada.
  Inspector y notas se registran en `modulos/registro.ts`. El panel del inspector
  reutiliza el lector de solo lectura y permite elegir un proyecto real; no hay
  otro servicio ni otro lector de archivos. Su importación es diferida.
- **Riel:** rótulos permanentes, miniaturas esquemáticas de tablero/trabajo,
  contadores de tareas en curso, decisiones pendientes y proyectos cargados.
  La flecha aislada se convierte en un acceso reconocible a Proyectos, con estado
  expandido. Las miniaturas son geometría CSS de la disposición, no capturas
  inventadas ni imágenes de proyectos.
- **Escritorio vacío:** componente pequeño en `modulos/escritorio/`, con marca
  propia, superficie de cristal, jerarquía de lectura y acciones existentes:
  abrir proyecto, nueva tarea en pausa, añadir panel, recuperar trabajo y fondo.
  Nueva tarea se deshabilita sin proyectos. El diálogo y selector de fondo se
  cargan al solicitarlos; no se duplica su lógica.
- **Barra superior:** cápsulas con borde y reflejo de los tokens actuales;
  proyecto › rama/base permanece legible, envuelve nombres largos y no desaparece
  bajo 1050 px. Se conserva la lectura Git compartida; no se hacen consultas
  adicionales ni se inventa una rama sin datos. El alto tiene scroll para nombres
  extremos en ventanas pequeñas.

## Accesibilidad y rendimiento

Controles del dock de al menos 2,75 rem, foco visible, rótulos españoles, nombres
accesibles, estados escritos, campos con etiqueta y límites de longitud. Se
conservan tema claro, movimiento reducido y las preferencias existentes. Las
superficies con reflejo tienen fallback para modo sólido y motores sin cristal.

No se añadieron dependencias, fuentes, imágenes, animaciones, blur ni trabajo
periódico. Se conserva el SVG del panda y se usa geometría CSS para las miniaturas.
El asistente y el inspector permanecen diferidos; el selector de fondo deja de
importarse directamente desde `Ventana`. Las mediciones de barras reutilizan el
`ResizeObserver` existente. No se afirma una mejora medida de arranque, memoria,
tamaño total instalado o fluidez: falta comprobarlos con la app nativa.

La referencia fue la captura suministrada y la descripción pública de
[Deska](https://deska.dev/), consultada como dirección visual. No se copiaron
código, textos, marcas ni recursos. Se conserva la identidad Quimera.

## Verificación

Desde `prototipo/`:

- `bun test src`: **460 pruebas correctas, 0 fallos**.
- `bun run check`: **0 errores y 0 avisos**. Archivo más largo: 941 líneas,
  bajo el límite de 950; los componentes añadidos están bajo 100 líneas.
- `bun run build`: correcto.
- `bun run build:movil`: correcto.
- `bun scripts/contraste.ts`: **94 pares correctos, 0 fallos**.
- Detector mecánico de interfaz: sin hallazgos en los componentes inspeccionados.
- `git diff --check`: correcto.

`modulos/escritorio/principal.test.ts` protege estructura de la cuadrícula,
umbrales relativos al texto al 150 %, conservación de controles, salto de los
indicadores, fallback sólido, registro y carga diferida, teclado del menú y
borrador del panda sin envío automático y apertura de proyectos en el menú
correspondiente al dispositivo. Se actualiza la regresión del asistente
para su nueva ubicación dentro del dock. Son pruebas de contratos CSS y código,
**no mediciones de cajas ni capturas renderizadas**.

## Decisiones y comprobaciones pendientes

- Se priorizan la identidad del panda y su acceso permanente, incluso con la
  antigua preferencia de ocultarlo. El modo compacto mantiene discreción y
  suprime los avisos. Esta decisión responde a la petición explícita del dock.
- Se conserva «Base» cuando no existe rama leída; no se fuerza `main` ni se
  consulta Git en segundo plano para decorar la cabecera.
- El servicio de inspección visual no estuvo disponible: inventario de apps vacío,
  fallo de inicio de Computer Use y host de navegador no disponible. No se pudo
  obtener una captura nueva de la app ni verificar visualmente WebKit/Tauri,
  150 %, temas sobre fondos personalizados, lector de pantalla o Android real.
- No se ejecutaron Node, Playwright, Electron ni Chromium. No se instalaron ni
  descargaron dependencias. No se tocaron Rust, llaveros, servicios reales, datos
  remotos ni el estado de Git; no corresponden pruebas de crates en esta entrega.
