# Apariencia de Quimera inspirada en Deska

La evolución actual del escritorio de Quimera se describe en
[ESCRITORIO-QUIMERA.md](ESCRITORIO-QUIMERA.md).

Alcance solicitado: la apariencia de toda la aplicación. Implementación en los
componentes Svelte existentes y sus estilos compartidos. Se mantienen los
contratos de servicios, la autenticación, el motor del navegador y las acciones
de los programas conectados.

## Referencia y límites de la inspección

La referencia visual es la captura suministrada: escritorio cálido, paneles
oscuros elevados, bordes finos, navegación tipo dock y acentos coral.

El archivo `Deska-2.7.0-win.zip` supera el límite de transferencia de 32 MiB de
la herramienta disponible. No se inspeccionó su contenido, no se ejecutaron
sus binarios y no se determinó si utiliza Node, Electron u otra tecnología.
Esta entrega es una recreación visual original a partir de la imagen; no es
una conversión ni ingeniería inversa verificada del código de Deska.

## Implementación

- Estructura visual de Deska con la paleta roja y azul pastel solicitada después:
  modo claro con fondo `#F6FAF9`, texto `#211B1B`, rojo `#8C0E03`,
  secundario `#A9D8E8` y acento suave `#D8EFF5`.
- Modo oscuro con fondo `#211B1B`, texto `#F6FAF9`, superficies azules
  atenuadas y rojo de acción `#B83228`; el rojo de texto se aclara a `#FFB8AE`.
  Los botones secundarios conservan el azul pastel con texto oscuro.
  El fondo del escritorio acompaña la paleta azul en ambos temas.
- Marco de trabajo con fondo texturado estático, barra superior compacta,
  paneles con relieve y navegación lateral independiente.
- Tablero de tareas, chat, diseño, ajustes, tarjetas y controles comparten
  superficies, bordes y colores. Los datos que muestran siguen siendo los de Quimera.
- El tema oscuro y el dock compacto son valores iniciales cuando no existe una
  preferencia guardada; se respetan las elecciones previas del usuario.
- Se mantienen el tamaño de texto, paletas para daltonismo y movimiento reducido.
- `workspace-grain.svg` es una textura decorativa original, sin scripts ni animación.
  No se incorporaron recursos del archivo de Deska ni sus marcas de producto.
- No se añadieron controles decorativos que aparenten cerrar o minimizar ventanas
  nativas, ni paneles con datos de personas o agentes inventados.

## Refinamiento del tablero y los paneles

- Vistas rápidas Todas, Activas y En pausa, combinables con la búsqueda y el
  selector de estado. Activas incluye tareas trabajando, con errores o que
  requieren al operador; En pausa corresponde al estado dormida.
- Tarjetas con proyecto, título, resumen real y menú visible que reutiliza las
  acciones existentes. Escape devuelve el foco al botón que abrió el menú.
- Cabecera Svelte compartida para conversación y fases, con el nombre real del
  proyecto o tarea. Burbujas neutras, iconos de rol y compositor con acento rojo.
- Los filtros se pueden activar con teclado sin abrir accidentalmente una tarea.
  Se conservan las confirmaciones y la indicación de consumo de cuota del chat.

## Modo oscuro glass

El tema oscuro utiliza superficies translúcidas, reflejos estáticos y blur de
22 px en el marco principal, navegación y barras. Conserva la paleta roja y
azul pastel; campos de escritura y menús mantienen mayor opacidad para leer.
El tema claro conserva sus colores y superficies opacas.

El blur del panel principal y de los laterales vive en una capa decorativa con
`pointer-events: none`, para conservar las coordenadas de menús flotantes y
las herramientas del navegador. No se añaden animaciones al efecto.

`glass.css` activa las transparencias solo cuando existe soporte de
`backdrop-filter` y no se solicita `prefers-reduced-transparency: reduce`.
La marca raíz `data-solido` o `.solido` también conserva las superficies opacas.

## Verificación

Desde `prototipo/`:

```sh
bun test
bun --bun svelte-check --tsconfig ./tsconfig.json
bun run build
CASTOR_TEST_CHROMIUM_BIN=/usr/bin/chromium bun run test:design
```

Las pruebas de navegador cubren ambos temas, navegación, tareas, chat, diseño,
login, portal, móvil, accesibilidad, valores iniciales y conservación de
preferencias. Utilizan componentes de producción con datos y respuestas
aislados exclusivamente en los archivos de prueba. No verifican la ejecución
nativa de agentes ni sustituyen pruebas de integración en Windows/macOS.
