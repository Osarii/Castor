# Estilo visual de escritorio, sacado de Hoy

> **Actualizado el 2026-12-22:** en el escritorio, «te necesita» se marca con caminos rojos y no con rojo pleno. Donde este archivo diga otra cosa, manda la sección de caminos de [SKILL.md](../SKILL.md).

Rutas desde `prototipo/`. HOY = `src/lib/modulos/hoy/`. Valores leídos del código en `claude/hoy-escritorio-9c67d4` (a9a2c54e). **[J]** = lo dijo Jared; **[D]** = lo decidió la sesión de Hoy.
«Aprobado» acá significa poco: Jared pidió unir Hoy a `integrado` y después cambió el bloque rojo por caminos. Del menú corto nunca opinó: no lo des por aprobado.

## 1. Principios, en orden
1. **Un solo foco por pantalla.** Una cosa grande arriba y el resto callado. El escritorio anterior mostraba todo a la vez, con cajas; el iPhone, no. [D, a partir de la queja de J]
2. **La figura es la interfaz.** El hexágono de vigas del logo muestra el avance real, un lado por fase. Responde a «el logo tiene un estilo muy diferente a la interfaz» [J].
3. **Fondo pleno, sin cajas.** Se separa con espacio y tamaño de letra. Nada de tarjetas con borde, vidrio ni sombras. [J: «las cards se ven mal», «muy sólida»]
4. **El color significa algo.** Rojo = te necesita; verde = trabaja; marfil/tinta = listo; gris azulado = pendiente. Fuera de eso, no hay color. [D]
5. **Letra grande para lo que importa, poca letra en lo demás.** [D]
6. **Acciones solo cuando hacen falta.** Las que ofrece el motor; en las filas aparecen al pasar el mouse. [D]
7. **Lo activo se destaca quieto.** Nada de bordes que brillan ni glow. [J, regla]
8. **Movimiento una vez y con sentido,** con el motor propio. [J: motor propio] [D: una vez]
9. **Rápido y sin saltos.** Volver a una pantalla muestra lo último que se vio. [J, por quejas]

## 2. Valores
### Color (`src/app.css`: claro 116–119, oscuro 191–194, alerta 196–197)
| Variable | Claro | Oscuro | Papel |
|---|---|---|---|
| `--hoy-fondo` | #e5e1e6 | #12161f | Fondo de la página y su barra |
| `--hoy-fila` | #dbd5dd | #19202d | Fila bajo el mouse; menú y pie en claro |
| `--hoy-suave` / `-hover` | #d5ced8 / #cac2ce | #1e2534 / #29324a | Botón secundario, silueta de carga |
| `--hoy-lleno` / `-hover` | #171c26 / #2a3244 | #f1ebec / #ffffff | Botón principal |
| `--hoy-sobre-lleno` | #f1ebec | #171c26 | Texto del botón principal |
| `--hoy-titulo` | #171c26 | #f1ebec | Títulos y foco de teclado |
| `--hoy-verde` | #59631c | #a8b64f | Texto «trabajando» |
| `--hoy-rojo-texto` | #802330 | #eb8f9b | Texto de atención en una fila |
| `--figura-lista` | #2b3347 | #f1ebec | Lado terminado; barra de cuota |
| `--figura-curso` | #7b882b | #a8b64f | Lado en curso |
| `--figura-atencion` | #b23a49 | #c04a57 | Lado que falló; cuota baja |
| `--figura-pendiente` | #c3bbc7 | #343e54 | Lado pendiente; pista de la barra |

Texto común: `--txt` principal, `--txt2` secundario, `--txt3` solo datos menores.
Caminos de «te necesita»: `--camino-1/2/3`, en claro #b23a49, #d3a3aa y #c4737e; en oscuro #992f3d, #5e2430 y #7a2430. Botón urgente de una fila, igual en ambos temas: `--alerta-fondo` #992f3d, `--alerta-suave` #7a2430 y `--alerta-titulo` #f1ebec.

### Letra
Usá `var(--titulo)` y `var(--sans)`, nunca un nombre de fuente. `app.css` 505–506 las deja en Barlow Condensed y DM Sans; las capturas de Jared se ven así.
| Uso | Tamaño | Peso | Otros |
|---|---|---|---|
| Título de portada | `clamp(30px, 5.3cqi, 62px)` | 700 | interlínea 1.04, −.035em, `text-wrap:balance` |
| Número dentro de la figura | `clamp(44px, 10cqi, 118px)` | 700 | interlínea .92, −.04em |
| Nombre del proyecto sobre el título | 18px | 600 | margen inferior 8px |
| Línea «trabajando» | 19px | 600 | verde |
| Detalle | `clamp(15px, 1.65cqi, 19px)` | normal | 1.42, máx. 34em, corte a 3 líneas |
| Dato («Fase 6 de 6») | 16px | 600 | |
| Título de sección (h3) | 21px | 700 | −.015em |
| Nombre de fila / su estado | 17px / 14px | 600 / normal | |
| Cuenta «3/6» | 17px | 600 | `tabular-nums`, a la derecha |
| Nota | 14px; 13px en cuotas | normal | |

### Espacios, radios y botones
- Portada: grilla `minmax(0,480fr) minmax(0,688fr)`, hueco `clamp(20px,3cqi,40px)`, alto mínimo `min(492px,56vh)`, relleno `20px clamp(24px,5cqi,64px) 20px clamp(20px,3cqi,40px)`.
- Contenido: `minmax(0,1fr) 300px`, hueco `32px 56px`, relleno `26px clamp(20px,5cqi,64px) 32px clamp(20px,3.6cqi,48px)`.
- Botón de portada: alto 50, relleno 0 26, radio 25, 17px/650; separación 10. Uno lleno y como máximo uno suave.
- Botón de fila: alto 34, relleno 0 15, radio 17, 14px/600.
- Fila: alto mínimo 58, radio 12, sale −12px a los lados para alinear el texto con el título.
- Barra: alto 9, radio 3, separación 5. Menú lateral: 232 de ancho; Hoy, Proyectos, Conversar y Apps en `--titulo` grande sin ícono, y la selección con corte diagonal.
- Barra de arriba: buscador y botones de 36 de alto, sin borde y con esquinas cortadas. Barra de abajo: `shell/BarraEstado.svelte`, con una barra inclinada por cuenta.
- Iconos: `<Icono nombre>` con los trazos propios de `src/lib/iconosTrazos.ts` (24×24, rectas, detalle al 60 %). Si falta uno, dibujalo ahí; muestra en `tests/design/iconos.html`. No uses `lucide-svelte`.

### `FiguraProyecto` (`HOY/FiguraProyecto.svelte`)
Portada: `inline-size:min(100%,440px,50vh)`, sin `tamano`. Lista: `tamano={42}`. Menú: 34 y barra de abajo: 24, con `gruesa`, porque la viga fina se pierde; `viva` si alguien trabaja. Color según `--figura-*`: para otro fondo, redefiní esas variables en el contenedor.
Ilusiones, solo en la figura grande: `presenta` (llega desde otro ángulo la primera vez) e `ilusion` (`cubos` de día, `tunel` de noche, con un agente trabajando). Quieta, la figura lleva el túnel detenido adentro. El centro queda libre: los números van en el texto. Si de verdad hace falta un número o una letra, pasá `centro` y no se dibuja nada adentro.

## 3. Recetas
- **Portada:** `HOY/PortadaHoy.svelte`. Figura a la izquierda; a la derecha proyecto → título → detalle → dato → acciones → nota. Tres estados: trabaja, te necesita, reposo. La elige Rust (`fiber-rs/src/portada_hoy.rs`), no Svelte.
- **Te necesita:** clase `alerta` con `CaminosHoy` sobre el fondo normal. Solo si algo reciente espera una decisión; lo detenido hace días queda en la lista, sin rojo (`candidatosHoy`, `conAtencion`). Un lugar con caminos por pantalla.
- **Lados de la figura:** `ladosProyecto(fases)` y `ladosDeTareas` en `HOY/portadaHoyModelo.ts`. Con 1–2 fases sigue siendo polígono; tope de 12 lados, y el grupo toma el estado más urgente.
- **Lista:** `HOY/ListaProyectosHoy.svelte`: figura 42 + nombre + estado · acción · cuenta. Seis filas (`FILAS_HOY`), más las que urgen, y «Ver los N proyectos». Lo de la portada no se repite.
- **Acciones al pasar el mouse:** `.accion` con `opacity:0`, visible con `li:hover`, `li:focus-within`, `.urge` y `@media (hover:none)`. Así también funciona con teclado.
- **Botones del motor:** `HOY/BotonAccionHoy.svelte` ya maneja ocupado, error y aviso de cuota. No llames al motor por tu cuenta.
- **Barras:** `HOY/CuotasHoySimple.svelte` + `use:progreso`. Una por cuenta; gris si no hay dato, y el texto lo dice.
- **Carga:** `memoriaHoy()` (`HOY/memoriaHoy.ts`) guarda lo último por cuenta de usuario. La silueta (`HOY/CargaHoy.svelte`, dentro de `CargaEscritorio`) repite las medidas reales y sale solo si la primera carga pasa de 1 s.
- **Vacío:** una frase y la acción que sigue, sin ilustración: «Nada te necesita» + «Nuevo proyecto».

## 4. Movimiento (`src/lib/ui/movimiento`; anotarlo en `docs/catalogo-movimiento.md`)
| Qué | Función | Valores |
|---|---|---|
| Título, por palabras | `revelarTexto` | dur .5, cada .04 |
| Resto de la portada | `desde` | y 14, opacidad 0, .42, `power4.out`, escalonar .05 |
| Filas | `desde` | y 8, opacidad 0, .32, `power3.out`, escalonar .035 |
| Barras | `progreso` | .68, `power4.out` |
| Figura al entrar (`entra`) | `lienzoVisible` | 900 ms, todos los cuadros de la pantalla |
| Fase en curso o fallida (`viva`) | `lienzoVisible` | ciclo 2,4 s a 30 cuadros; en curso se abre 6 %, fallida baja a 40 % de opacidad |

- La entrada pasa una vez: `{#key clavePortada(...)}` cambia con el estado, el proyecto o la fase, no con cada avance.
- **Quieto:** figuras pequeñas, cambios al pasar el mouse, silueta. Todo se detiene con `movimientoReducido()`, y la figura también sin foco u oculta.
- Prohibido: `@keyframes` sueltos, border beam, glow, vidrio.

## 5. Textos
- Voseo de Costa Rica, frases cortas, sin jerga técnica: «Podés continuarla cuando querás».
- El título dice qué pasó: «La fase se detuvo», «La revisión quedó incompleta», «El cierre no terminó».
- Acciones con verbo: Continuar, Volver a auditar, Pausar, Ver la fase, Ver qué hizo. En marcha: «Continuando…».
- Decí el costo antes del clic: «Autoriza un intento más y usa cuota del agente.»
- Sin contradicciones ni ceros inventados: si falta el dato, «Sin dato».

## 6. Ventana, temas y acceso
- `container-type:inline-size` en la página; tamaños en `cqi` y `@container`, no `@media` por ancho: el menú y el panel cambian el espacio real.
- Cortes por ancho del contenedor: 860 (cuotas a 240), 680 (una columna), 520 (sin cuenta; solo acciones urgentes). En 1100×700 la portada baja a 56vh y la figura a 50vh.
- En claro, menú y pie toman `--hoy-fila` con `.de-hoy` (`src/lib/shell/Principal.svelte` 696–701). Cada tema tiene sus valores, no es una inversión.
- Foco: `outline:2px solid var(--hoy-titulo)`, separación 3px en la portada y −2px en filas. Escape vuelve de la fase a Hoy y el foco va al título.
- Figura con `role="img"` y lectura («Fase 3 de 6»); el lienzo lleva `aria-hidden`. Barras con `aria-label`. Listas con `use:navegarFilas` y `data-fila`.
- El estado nunca va solo por color: siempre hay texto.

## 7. Trampas
- `src/lib/ui/glass.css` aplica estilos globales a `.barra`, `.tarjeta`, `.panel-vidrio` y otras: pisó las barras de cuota. Usá nombres propios (`pista-cuota`).
- Las reglas globales de `button` ganan en peso: los botones de fila necesitaron `!important` en el fondo.
- `scrollIntoView` movía la ventana entera. Desplazá solo si el menú desborda.
- Un lienzo recorta lo que entra desde afuera: `entra` lo agranda 130 % con margen −15 %.
- El navegador de ensayo no tiene foco y la figura sale quieta. Para verla moverse, simulá `document.hasFocus`.
- No pidas historiales enteros: `eventos` mandaba unos 80 MB a la interfaz y causaba los tirones. Usá `servicioObjetivos.historial`. Pasos y eventos de una fase son caros: solo si se muestran.
- Esperá las fechas antes de elegir el foco; si no, la portada elige uno y salta a otro.
- Hay pruebas que leen el código como texto: `src/lib/ui/sinBordeBrillo.test.ts`, `src/lib/ui/IconoAgente.test.ts`, `src/lib/shell/menuCorto.test.ts`, y para Fases `src/lib/modulos/persistente/{planFasesModelo,datosNegocioModelo,hechosActividadModelo}.test.ts`. Actualizá la intención, no la borres.
- `tauri dev` no notó un cambio hecho solo en `fiber-rs`. Tope de 950 líneas por archivo.
- Ensayo: `tests/design/hoy.html?estado=trabaja|alerta|reposo&tema=dark|light&proyectos=N&carga=ms`.

## 8. Qué dijo Jared
**Sobre el aspecto [J]:** «la app se ve muy fea», «Como muy solida», «las cards se ven mal», «la app se ve antigua», «no tiene esos acabados como la de iphone por ejemplo», «el logo tiene un estilo muy diferente a la interfaz».
**Rechazos y correcciones [J]:**
- Borde de luz: «ese borde que brilla no, quítalo y que sea una regla, se ve horrible» (16 dic, otra sesión; está en la memoria del proyecto).
- Velocidad: «dura mucho en cargar hoy», «no esta optimizada», «la figura carga a 4 fps».
- Barras de carga genéricas: «el body no tiene nada que ver con la pagina que carga». Con la silueta ya hecha: «es necesario que salga ese skeleton?».
- Error: «Cuando este en error que parpadee el logo o el fondo no se».
**Le gustó [J]:** que la figura de Conversar gire, y pidió que «las partes de adentro tambien se muevan»; la velocidad final: «Así está bien».
**Decisiones de la sesión, sin opinión suya [D]:** menú corto con «Más herramientas», seis filas, parpadeo solo en la pieza que falló, acciones al pasar el mouse, panel lateral cerrado en Hoy, silueta después de 1 s, y todos los tamaños de la sección 2.
