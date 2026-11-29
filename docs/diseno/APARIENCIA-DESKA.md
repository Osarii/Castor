# Apariencia de Quimera inspirada en Deska

La evolución actual del escritorio de Quimera se describe en
[ESCRITORIO-QUIMERA.md](ESCRITORIO-QUIMERA.md).

Alcance solicitado: la apariencia de toda la aplicación. Implementación en los
componentes Svelte existentes y sus estilos compartidos. Se mantienen los
contratos de servicios, la autenticación, el motor del navegador y las acciones
de los programas conectados.

## Referencia y límites de la inspección

La referencia vigente son las capturas suministradas, en especial
`capturas/deska/demo.png`, y la lectura pública de [deska.dev](https://deska.dev/)
el 29 de noviembre de 2026. Se observó la separación de barras por función,
la densidad de las ventanas y la relación entre dock, asistente y escritorio.
La búsqueda web entrega la descripción de la demo; no permite verificar sus
interacciones renderizadas. No se descargó ni ejecutó su aplicación, ni se
copiaron código, estilos, textos, marcas, iconos, fondos o imágenes.

La evolución implementada y sus límites están en
[la entrega nocturna](../noche/diseno.md), que prevalece sobre las descripciones
anteriores de barras y paneles de este documento.

## Implementación

- Paleta vigente **C, Grafito y rojo**, mediante `prototipo/src/app.css`.
  Sustituye las paletas anteriores y conserva la estructura visual del compañero.
- Claro: fondo `#F5F5F6`, panel `#FFFFFF`, texto `#17181A`, superficie suave y
  selección `#E3E4E8`, acento `#B4232A` con texto `#FFFFFF`.
- Oscuro: fondo `#121315`, panel `#1D1F22`, texto `#ECECEE`, superficie suave y
  selección `#3A3D43`, acento `#E5484D` con texto `#121315`.
- Rojo como único color de marca y secundarios grafito. El texto rojo utiliza
  `--pri-t` (`#A01F25` claro, `#FF969A` oscuro) para AA sobre selecciones y tintes.
  Éxito verde, aviso ámbar y error rosado con mensaje o icono además de color.
  Logo y panda conservan sus recursos originales.
- Cápsula de identidad y ruta a la izquierda, acciones independientes a la
  derecha; riel flotante de iconos grandes y proyectos/filtros desplegables.
  Dock por grupos con ventanas, asistente al centro y atención/consumo.
  Se conservan el fondo guardado y la textura original cuando corresponde.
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

Ambos temas utilizan reflejos estáticos y blur de 10 px en la capa exterior
de las ventanas, el riel y las cápsulas superiores. El dock usa tinte sin blur. Conserva la paleta C;
campos, paneles de lectura y menús son opacos para conservar el contraste sobre
fondos personalizados. El árbol desplegable tiene 96% de opacidad en ambos temas; paneles, campos y
tarjetas de lectura son opacos. El centro de ventana tiene 93% de opacidad.

El blur del panel principal y de los laterales vive en una capa decorativa con
`pointer-events: none`, para conservar las coordenadas de menús flotantes y
las herramientas del navegador. No se añaden animaciones al efecto.

`glass.css` activa las transparencias solo cuando existe soporte de
`backdrop-filter` y no se solicita `prefers-reduced-transparency: reduce`.
La marca raíz `data-solido` o `.solido` también conserva las superficies opacas.

## Verificación

Desde `prototipo/`:

```sh
bun test src
bun run check
bun run build
bun scripts/contraste.ts
```

La suite de interacción existente contempla ambos temas, navegación, tareas, chat, diseño,
login, portal, móvil, accesibilidad, valores iniciales y conservación de
preferencias. Utilizan componentes de producción con datos y respuestas
aislados exclusivamente en los archivos de prueba. No verifican la ejecución
nativa de agentes ni sustituyen pruebas de integración en Windows/macOS.

La entrega de paleta C no ejecuta navegador ni Playwright. Evidencia y límites:
[paleta-c.md](../noche/paleta-c.md).
