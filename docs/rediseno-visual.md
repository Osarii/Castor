# Quimera · brief del rediseño visual (ronda 5)

## Brief

**Interfaz de operación** para entender proyectos, tareas de agentes y decisiones humanas en una sola lectura. La escena es una jornada de trabajo en escritorio: hay que distinguir qué está ejecutándose, qué requiere aprobación y qué revisar sin aprender una metáfora nueva. Suposiciones de producto heredadas solo del pedido: ver `PRODUCT.md`.

### Jerarquía y composición

1. Una columna estructural fija para proyectos y tareas; el estado se escribe con palabra y señal gráfica.
2. El área principal comienza con ubicación y nombre de la tarea/proyecto, después pestañas, contenido y una franja amplia de **Siguiente paso** al pie. Esta secuencia explica dónde estoy → qué pasa → qué hago.
3. En tareas, pestañas con nombre visible (Chat, Fases, Diff, Diseño); en proyectos, el tablero presenta fases en una secuencia legible, no un lienzo infinito.
4. El encabezado contiene búsqueda, avisos y tema; el menú Más agrupa Reuniones, Reportes y Biblioteca.
5. Bajo 1100 px se compacta la navegación; a 720 px se vuelve menú accesible. Ningún texto o acción depende de hover.

Se entiende sin explicación porque la estructura sigue la relación real proyecto → tarea → pestaña, y la acción queda junto al estado que la justifica.

### Escala de espaciado

Base 4 px: 4, 8, 12, 16, 24, 32, 40, 48. 4/8 para controles densos; 12/16 para grupos; 24/32 entre secciones; 40/48 para separar regiones. La escala regular permite reconocer agrupaciones por proximidad.

### Escala tipográfica

Bricolage Grotesque para títulos y UI: 12, 14, 16, 20, 28, 36 px; JetBrains Mono solo para ramas, código y medidas: 12–13 px. Pesos 400/500/600/700 y altura de línea 1.45 para lectura. Los tamaños diferencian jerarquía sin convertir controles en decoración.

### Sistema de color por rol

Colores base obligatorios: bosque `#0B3D2E`, hoja `#1E6B43`, lima `#7CB342`, crema `#F6F3E8`, salvia `#8FA89A`. Claro: crema como fondo, superficie blanca cálida, texto bosque profundo. Oscuro: fondo verde casi negro, superficies separadas por luminancia, texto crema. Variables semánticas: `--fondo`, `--superficie`, `--superficie-secundaria`, `--texto`, `--texto-secundario`, `--borde`, `--acento`, `--exito`, `--atencion`, `--informacion`, `--error`, `--foco`. Ámbar `#B9791E`/`#E0AA5C` solo para atención; azul `#4F7FA6`/`#86ADCF` para información. Se verificará contraste AA de pares reales en ambos temas; cada estado también tendrá etiqueta e icono.

El verde de marca permanece en acciones y estados que corresponden; el ámbar y azul nombran su función, así el color confirma texto en vez de sustituirlo.

### Formas y elevación

Paneles rectos de 10–14 px de radio, controles 8 px, píldoras solo para estados compactos. Separación principal mediante superficie y borde; sombra baja solo para menús o paneles superpuestos. La diferencia geométrica y tonal muestra qué se puede abrir y qué pertenece al flujo.

### Movimiento

Cambios de selección, apertura y confirmación en 150–220 ms, con salida suave y sin rebotes. El estado girando solo comunica trabajo real y se acompaña de «Trabajando». `prefers-reduced-motion` quita la rotación y conserva texto/forma/color. El movimiento confirma una acción; no distrae de la revisión.

### Iconos

Set propio de SVG lineal de 18 px, trazo uniforme 1.8, esquinas redondeadas, sin rellenos ornamentales. Siempre junto a etiqueta textual en estados y navegación; icono sin texto solo cuando hay nombre accesible claro y tooltip.

Cada icono refuerza una palabra constante, por lo que se reconoce sin exigir memoria visual.

### Principios de uso

- Un botón primario por vista, con verbo que describe el resultado y gasto de cuota cuando corresponda.
- Siguiente paso en una región horizontal amplia con contexto y acción.
- Vistas vacías explican la próxima acción real; errores explican recuperación.
- Foco visible, navegación de teclado y Escape para regresar un nivel.
- Sin adornos que no indiquen jerarquía, estado o acción.

## Dirección aplicada desde Impeccable

La herramienta asignó la dirección 5 de la lista fundamentada con una tirada degradada: no hubo challengers porque el servicio de catálogo no respondió; tampoco se generaron tarjetas de calidad. La dirección elegida, limitada por la petición, es la mesa de revisión secuencial descrita abajo. Se continuó en modo código porque el producto es una app de operación y el modo Operate así lo indica.

Lista de sistemas candidatos considerados: guía de operaciones ferroviarias (secuencia y estado legibles), expediente de revisión editorial (comentario anclado y respuesta), partitura (fases que dependen entre sí), agenda de atención profesional (prioridad y retorno), señalética de edificio (wayfinding sin texto técnico), registro contable (trazabilidad), mapa de transporte (ramas y estado distribuido). La dirección asignada fue una mesa de revisión secuencial: se apoya en notación de agenda y expediente únicamente para tipografía, paleta, densidad y feedback anclado; navegación y controles siguen patrones web convencionales.

La solicitud ya especificaba la dirección con detalle y la decisión de marca, por eso se usó como dirección vinculante cuando el servicio no ofreció alternativas. No hubo aprobación interactiva; no se expuso dato externo ni se envió el código del proyecto al servicio de sorteo.

## Dirección revisada

El nombre Quimera y la petición de referencias empujan con facilidad a copiar un tablero infinito de agentes o un panel genérico de SaaS. Ambos serían disfraces y no ayudan al dueño a aprender. La dirección elegida es una **mesa de revisión secuencial**: jerarquía de lista por proyecto, trabajo activo al centro y decisión explícita abajo. Orca aporta el manejo de tareas y revisión; SymVibe aporta el mapa de estados y la relación entre fase, salida y Git. La voz tipográfica y el color son de marca Quimera, no de las referencias.

## Reglas de las referencias

- Orca: se adopta proyecto/tarea, estado legible, atajos, revisión con comentarios por línea y envío explícito al agente.
- SymVibe: se adopta panorama de estados, salida reciente y datos Git por tarea; el tablero es secuencial y con zoom solo donde la vista actual ya lo soporte.
- Reseñas: se evita el paralelismo masivo, costo oculto, información Git global ambigua, estado de agente desactualizado, idioma inglés y vistas sin salida. Se parte de una fase a la vez.
- Evidencia: las reseñas de SymVibe son mayormente del fabricante y las cifras de recursos de Orca son anecdóticas; no se convierten en afirmaciones dentro de la app.

## Alcance visual

Se reconstruyen los estilos globales y las superficies del flujo principal: navegación, encabezado, lista/proyecto/tarea, pestañas, Chat, Fases, Diff, Diseño, tablero y Más. La lógica/servicios existentes se conservan. La maqueta de desarrollo, si es necesaria, se rotula y nunca sustituye datos de la aplicación.

## Captura y auto-crítica final

`prototipo/visual.html` es una maqueta local de desarrollo con datos explícitamente ficticios, enlazada a los tokens reales y fuera de `vite.config.ts` como input del bundle. Se intentó capturar 1440 px claro con Playwright; falló porque no existe el ejecutable Chromium en la caché. No se generaron capturas 1440/900 ni se vio el diseño renderizado. El puerto 5200 sirve el archivo, pero no se accedió a él mediante navegador. La herramienta de Impeccable detectó un borde lateral anticuado en Reportes; se corrigió. La segunda pasada quedó limpia. Los contrastes siguen pendientes de herramienta de navegador/cálculo sobre los pares efectivamente renderizados.
