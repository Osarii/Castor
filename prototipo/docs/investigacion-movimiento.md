# Investigación: movimiento suave en una app de escritorio

Esta investigación es la base de «Movimiento 2.0» de Quimera. Quimera es un escritorio local en Tauri + Svelte 5 que corre en el WebView de macOS (WebKit). El motor está en `src/lib/ui/movimiento/` y el catálogo en `docs/catalogo-movimiento.md`.

## 1. Por qué hoy «casi no se nota»

En pantalla se ve así:
- Las vistas aparecen de golpe y no hay ninguna coreografía.
- Las animaciones que sí existen recorren muy poco: entre 4 y 8 px, y una escala de .96.
- Duraban entre 0.16 y 0.34 s. El tempo de 1.6 las alargó, pero siguen siendo movimientos chicos y aislados.

**Conclusión:** lo que se percibe como suavidad no depende solo de la duración. Sale de tres cosas juntas:
1. **Recorrido:** la distancia que se mueve algo.
2. **Curva:** cómo acelera y frena.
3. **Coreografía:** qué se mueve, en qué orden y desde dónde.

Si se alarga un movimiento de 6 px, no se vuelve suave: solo se vuelve lento.

## 2. Qué dicen las referencias

- **Apple** (*Designing Fluid Interfaces*, en la skill `apple-motion`):
  - El movimiento tiene que poder interrumpirse y arrancar desde el valor que hay en pantalla.
  - Los resortes críticamente amortiguados son el valor por defecto.
  - Solo hay rebote cuando el gesto traía impulso.
  - Lo que entra y sale lo hace por el mismo camino, desde su origen.
  - Las superficies de vidrio «se materializan»: el desenfoque y la escala cambian juntos.
- **Emil Kowalski** ([great animations](https://emilkowal.ski/ui/great-animations), [7 practical tips](https://emilkowal.ski/ui/7-practical-animation-tips)):
  - La curva es lo más importante.
  - Para la interfaz conviene ease-out, que arranca rápido.
  - Lo que se ve cientos de veces al día (teclado, hover) no se anima o se anima muy poco.
  - Al pulsar, escala de .97.
- **Atlassian** ([applying motion](https://atlassian.design/foundations/motion/applying-motion)):
  - Lo pequeño dura unos 150 ms; lo mediano, 200 a 250 ms.
  - Las transiciones de página o de contexto duran 400 ms o más.
  - Las salidas son más cortas que las entradas.
- **Material** ([duration & easing](https://m1.material.io/motion/duration-easing.html)):
  - En escritorio, lo pequeño dura de 150 a 200 ms.
  - La curva «emphasized decelerate» se usa para lo que entra a la pantalla.
- **Rendimiento** ([Motion, tier list](https://motion.dev/blog/web-animation-performance-tier-list), [web.dev](https://web.dev/articles/animations-overview)):
  - La Web Animations API sobre `transform` y `opacity` corre en el compositor y no se traba aunque el hilo principal esté ocupado. GSAP y `requestAnimationFrame` sí se traban.
  - Safari puede pasar una animación al hilo principal sin avisar si usa algo que el compositor no soporta.
  - **Por eso Quimera se queda con su motor sobre la Web Animations API y no usa GSAP.**

## 3. Dos tipos de movimiento: interacción y momento

Esta es la idea que faltaba. Las referencias que piden menos de 300 ms hablan de **interacciones**. Quimera necesita además **momentos**.

| | Interacción | Momento |
|---|---|---|
| Qué es | Respuesta a algo que el usuario hace seguido | Cambio de contexto o de estado importante |
| Ejemplos | Pulsar, abrir un menú, cambiar de pestaña, cambiar el segmentado, comentar | Abrir un proyecto o una tarea, el Launchpad, la primera entrada de una vista, aprobar una fase, terminar una corrida |
| Duración en pantalla | 120 a 280 ms | 450 a 800 ms en total |
| Recorrido | Pequeño, de 4 a 12 px, o escala .97 | Grande, de 16 a 40 px, escala .92 a .96, o FLIP desde el origen |
| Coreografía | Ninguna, un solo elemento | En capas (ver §4) |
| Frecuencia | Cientos de veces al día | Unas cuantas veces por hora |

Si es con el teclado (j/k, escribir) o es scroll, es instantáneo siempre.

## 4. Coreografía de un momento, por capas

Un momento no anima todo a la vez ni en cascada por filas. Anima **capas**, de la más grande a la más pequeña, y las solapa:

1. **Superficie** (en t = 0): el contenedor llega desde su origen, por ejemplo el ícono del Launchpad o el botón que lo abrió. Escala .94 → 1, y 24 px → 0, con opacidad. Dura unos 0.55 s en pantalla.
2. **Cabecera** (en t ≈ +0.08 s): el título sube tras una máscara y el subtítulo se desvanece.
3. **Contenido** (en t ≈ +0.14 s): **un solo bloque** sube 16 px y aparece. No va fila por fila.
4. **Acciones** (en t ≈ +0.22 s): los botones principales aparecen, y el principal puede hacer un pequeño «asentamiento» de escala .96 → 1.

Todo junto dura unos 0.8 s, pero la superficie ya es usable desde los 0.2 s: **la coreografía nunca bloquea la entrada del usuario**.

Para salir, la superficie regresa a su origen en unos 0.3 s, sin coreografía interna.

La excepción a «no fila por fila» son los elementos **nuevos** que llegan por algo que pasó, por ejemplo un mensaje del agente o una tarea que entra a «Te necesita». Esos entran solos.

## 5. Curvas

- **Entrada y momento:** una cuártica `cubic-bezier(.25,1,.5,1)` (power3.out), o un resorte críticamente amortiguado. Arranca firme y frena largo.
- **Desplazamiento dentro de la pantalla** (FLIP, reordenar, pastillas): un resorte con amortiguamiento de 0.85 a 1, o `cubic-bezier(.65,0,.35,1)` (inOut), cuando el elemento ya estaba visible y solo se mueve.
- **Salida:** `cubic-bezier(.5,0,.75,0)` (power2.in), que acelera hacia afuera, con una duración de 60 a 70 % de la entrada.
- **Rebote:** back.out con un excedente de 1.2 a 1.4, **solo** para confirmar algo que hizo el usuario.
- La exponencial `.16,1,.3,1` deja de ser la curva por defecto: hace el 80 % del recorrido en el primer 20 % del tiempo y se ve como un salto.

## 6. Superficies de vidrio

- El Launchpad, los diálogos y los paneles «se materializan»: el velo sube su opacidad mientras la caja crece.
- `backdrop-filter` necesita también `-webkit-backdrop-filter` en el WebView de macOS.
- El desenfoque **no** se anima, porque es caro y en WebKit se pasa al hilo principal. Se deja fijo en el velo y se anima su opacidad.

## 7. Qué hace que algo se sienta «de app» y no «de web»

- No hay revelados al hacer scroll, ni cascadas de tarjetas al cargar, ni parallax, ni inclinación magnética, ni zoom al pasar el puntero.
- Todo nace de un origen: los menús de su botón, las ventanas de su ícono, los paneles de su borde.
- Cada vista se mantiene en su lugar al cambiar de pestaña: el contenido cambia con un fundido corto y no hay desplazamiento lateral.
- Hay continuidad: un mismo objeto viaja de una vista a otra con FLIP, por ejemplo el ícono del proyecto que se vuelve la cabecera.
- La respuesta va al bajar el puntero, no al soltarlo.

## 8. Rendimiento y accesibilidad

- Solo `transform` y `opacity`, y `will-change` solo mientras dura la animación.
- Interrumpible: arranca desde el valor que hay en pantalla.
- Con `prefers-reduced-motion` o el ajuste de la app, las entradas se reemplazan por un fundido de unos 120 ms, sin desplazamiento ni rebote.
- Hay que medir en el WebView real de macOS y no solo en Chromium.

## 9. Valores propuestos para Quimera (tiempo en pantalla)

| Token | Uso | Duración | Recorrido |
|---|---|---|---|
| `pulso` | Respuesta al pulsar | 0.12 s | escala .97 |
| `control` | Menú, popover, segmentado | 0.24 s | escala .95, 8 px |
| `panel` | Panel lateral, diálogo | 0.42 s | 24–32 px, escala .96 |
| `momento` | Superficie de una vista o un proyecto | 0.55 s, más la coreografía | 24–40 px, escala .94 o FLIP |
| `salida` | Cualquier salida | 60–70 % de su entrada, máximo 0.3 s | el mismo camino |
| `confirmar` | Rebote al confirmar | 0.45 s | 1 → 1.2 → .95 → 1 |

Estos valores sustituyen el tempo global como única palanca. El tempo queda como ajuste fino.
