# Barras y respuesta de ventanas

Fecha: 27 de noviembre de 2026. Alcance: interfaz en `prototipo/src`.

## Cambios

- `BarraTitulo` arriba y `BarraEscritorio` abajo, también en pantalla angosta.
  La navegación móvil del riel queda dentro del cuerpo, inmediatamente encima
  de la barra de ventanas, para conservar su acceso con el pulgar.
- «Añadir panel» abre hacia arriba, con altura limitada al espacio entre barras;
  el detalle de IA abre hacia abajo. Un único `ResizeObserver` mide el área y las
  barras; sus bordes también limitan los avisos de actualización. El aviso de
  máximo de ventanas permanece dentro del área de trabajo.
- Ambas barras reservan espacio para los controles fijos. Los nombres de
  ventanas y acciones pasan a iconos según el espacio; conservan `title` y
  nombres accesibles. Los umbrales en `rem` adelantan la compactación al
  aumentar el texto. El acceso a IA queda fuera del carril de pestañas.
- Se retiró la lupa, su cálculo de centros, sus eventos de puntero y su función
  de caída. No hay crecimiento sobre controles vecinos. Los carriles tienen
  espacio inferior para la barra de desplazamiento; en móvil pasan a otra fila.
- Indicadores de ventanas abiertas debajo de los botones, destinos de vuelo
  obtenidos del botón real del dock inferior y texto del recorrido actualizado.
- Se mantienen las acciones, el menú por teclado, el retorno del foco, los
  borradores de las ventanas minimizadas, la paleta por tokens y la preferencia
  de movimiento reducido. No se añadieron dependencias, motores ni recursos.

## Causas del trabajo extra encontradas en el código

1. Abrir, cerrar, minimizar y restaurar incrementaban `escritorio.organizar`.
   Además, cada marco dependía de la lista de ventanas visibles: todas volvían a
   repartir sus rectángulos. Eso cambiaba ancho y alto del contenido, sus
   consultas de contenedor y sus observadores mientras empezaba el movimiento.
   Se recuperó el mosaico automático solicitado en `ventanas-2.md`: trabajo y
   paneles se reparten al abrir, cerrar, minimizar y restaurar. La solicitud se
   separa de su aplicación: un solo efecto del escritorio publica las visibles
   y la revisión tras dos `requestAnimationFrame`. Así se pinta la entrada antes
   de redimensionar las demás. Al minimizar se espera a que terminen todos los
   vuelos; cerrar desde el marco solicita el reparto después del desvanecimiento.
   Los gestos rápidos cancelan la publicación anterior y comparten la última.
   Cada marco depende del área y de esa publicación, sin observar directamente
   la lista cambiante de ventanas ni volver a guardar posiciones al repartir.
   No se animan ancho/alto y no se asigna otra vez un rectángulo idéntico.
2. Los hijos se renderizaban antes del `onMount` que iniciaba la apertura.
   Las importaciones ya estaban diferidas, pero una vista cargada podía montar
   proyecto, chat o fases en el mismo cuadro. Ahora el marco muestra un marcador
   ligero y monta sus hijos tras dos `requestAnimationFrame`, dejando una
   oportunidad de pintura al movimiento. Se cancela el montaje pendiente al
   minimizar o desmontar; restaurar conserva el contenido ya montado.
3. La apertura leía el rectángulo antes de terminar la actualización reactiva
   inicial. Ahora espera `tick()` para medir el marco con su geometría aplicada.
4. La capa de cristal mantenía blur y sombra durante el vuelo. Ahora usa una
   superficie opaca sin esos efectos durante apertura, cierre y minimizar/
   restaurar. `will-change` solo existe mientras dura el vuelo. Transformación
   y opacidad se animan sobre el marco, sin animaciones por cada capa hija.
5. Apertura: 160 ms (antes 220); cierre: 100 ms (antes 140); minimizar: 280 ms
   (antes 600); restaurar: 200 ms (antes 320). El cierre comienza a desvanecerse
   al pulsar y retira el componente tras esos 100 ms. Minimizar arranca sin
   esperar otro cuadro y conserva el recorrido al botón y su reversión.

`medirPagina` en `Proyecto.svelte` observa ancho y solo cambia su estado al
cruzar un umbral: no se encontró una cascada autónoma que justificara modificarlo.
El guardado de sesión depende de destinos y minimización, no de cada cuadro de
movimiento ni de los rectángulos; se conserva su escritura inmediata.
`ContenidoVentana.svelte` conserva sus importaciones diferidas: el aplazamiento
común en el marco cubre tanto trabajo como paneles, sin duplicar planificadores.
El marco nuevo nace en su celda final; no lee posiciones persistidas ni usa
cascada. El reinicio comienza en mosaico, incluida una sesión con ventanas
minimizadas. Una visible llena el área; si las celdas no alcanzan 320 × 240 px,
solo se muestra la enfocada. Cada reparto quita la maximización de las visibles.
Mover y redimensionar mantienen el ajuste hasta la siguiente acción de reparto
o «Organizar»; enfocar una ventana visible no lo invalida. Cambiar el área
recalcula el mosaico o limita el ajuste manual vigente.
Restaurar, cerrar o desmontar durante una minimización libera su salida
pendiente. Sin movimiento, o sin un destino medible, también se libera sin
esperar un vuelo inexistente. Solo los vuelos de minimizar/restaurar se
revierten: minimizar durante la apertura inicia el recorrido completo al botón.
Estas son rutas de trabajo verificadas por lectura; sin perfilado no atribuyo
porcentajes del lag a cada una ni afirmo una mejora medida de FPS.

## Comprobaciones

- `bun test src`: 337 pruebas, todas correctas. Incluye solicitudes de mosaico
  para trabajo y paneles, conservación del ajuste al enfocar, publicación tras
  pintar la entrada, agrupación/cancelación de publicaciones, espera de todas
  las salidas y liberación al revertir/cerrar. Se conservan los casos de mosaico
  de una a seis ventanas, mínimos, límites, ausencia de solapes, montaje diferido,
  destinos de minimizar/restaurar en la barra inferior y persistencia de sesión.
- `bun run check`: sin errores ni advertencias; ningún archivo de código supera
  950 líneas (máximo del proyecto: 941).
- `bun run build`: correcto.
- `git diff --check`: correcto. Se conservó el trabajo pendiente de barras.

## Pendiente de verificación visual y medición

En el intento anterior, el acceso a pantalla falló: «Sky Computer Use service startup request failed» y
«The browser access host is unavailable». No se ejecutaron Playwright,
Chromium, Electron ni Node. Tampoco servicios reales, migraciones ni Rust.
No se modificó `lib/modulos/castor/**` ni se renombraron textos de marca.
En esta corrección no se volvió a intentar la inspección de pantalla; la
verificación se limitó a pruebas unitarias, chequeo estático y compilación.

Falta probar en WKWebView de macOS 14 sobre Mac Intel: 900, 1100, 1400 y 2000 px,
cuatro ventanas con títulos largos y cuatro paneles, texto al 100 % y 150 %,
ambos temas, teclado, menús, recorrido y movimiento reducido. También falta
medir tiempo al primer cuadro, cuadros perdidos, memoria y arranque antes y
después; la compilación por sí sola no garantiza fluidez ni menor consumo.
Revisar especialmente abrir/cerrar repetidamente, revertir minimizar a mitad
del vuelo, restaurar una ventana aún sin contenido y cambiar el ancho del área.

Decisión visible corregida: se mantiene el mosaico automático en todas las
acciones solicitadas. Se difiere una sola aplicación del tamaño de las demás
ventanas para dejar responder al marco y conservar el vuelo visible; el ajuste
manual dura hasta la siguiente acción de reparto. No se sustituye por cascada.
Los casos de interfaz de `tests/design` no se ejecutaron ni se
modificaron: quedan fuera del alcance `prototipo/src` y requieren Playwright.
