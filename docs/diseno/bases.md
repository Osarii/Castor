# Quimera · bases del rediseño (borrador para OK)

Fecha: 2026-11-23. Rama: `claude/ui-logica`. Alcance: `prototipo/src` (escritorio) y `src/movil`. No toca `fiber-rs` ni `src-tauri`.

## 0. Principio rector: una app, no una página web

Quimera tiene que sentirse como una app de escritorio (tipo Finder, Linear, Orca), no como un sitio:

- **Nada se desplaza como página.** La ventana es fija; solo desplazan las listas, el hilo y los paneles, cada uno por su cuenta.
- **Títulos de app, no de portada.** Fuera los `h1` de 28 px con párrafo explicativo («Empieza con un proyecto», «Escucha», «Quimera · biblioteca privada»). Cada vista lleva una barra de herramientas de 40 px con nombre, estado y acciones.
- **Densidad de escritorio.** Texto base 13 px, filas de 28 px en listas, controles de 28 px (32 px el principal). Sin tarjetas grandes con sombra flotando en el centro.
- **Controles nativos.** Botones con aspecto de botón de sistema (sin sombra de color ni «glow»), menús contextuales con clic derecho, atajos visibles en los menús, selección de texto solo donde tiene sentido (hilo, diff, notas).
- **Sin enlaces subrayados ni «→».** La navegación es por barra lateral, pestañas y ⌘J; los enlaces tipo web (p. ej. «Portal público de reportes →») pasan a botones o al menú.
- **Barra de título real.** En Tauri la barra superior es la de la ventana (zona arrastrable, semáforos de macOS a la izquierda); las pestañas viven ahí, una sola vez.
- **Errores y avisos como en una app:** banda delgada dentro de la vista o notificación del sistema; nunca un error técnico crudo en una caja flotante.

## 1. Referencias: qué tomamos

| Referencia | Qué hace mejor | Cómo se aplica en Quimera |
|---|---|---|
| **Orca** | Árbol proyecto → tareas con estado en vivo; pestañas por tarea; diff comentable; ⌘J | Árbol izquierdo como única navegación de trabajo; una sola fila de pestañas; diff con comentarios que se vuelven borrador |
| **SymVibe** | Estado «necesita al usuario» como eje; tarjeta con rama, último test y resumen | Bandeja «Te necesita» arriba del árbol con contador; tarjeta de fase con rama, verificación y resumen |
| **Reseñas** (`docs/resenas-orca-symvibe.md`) | Quejas: estados falsos, vistas sin salida, gasto sin aviso | Un estado = una fuente; toda vista con «volver»/Esc; el botón que gasta cuota lo dice |
| **Deska** ([deska.dev](https://deska.dev)) | App de escritorio (macOS/Windows/Linux). **Bandeja** con una fila por tarea agrupada en *Te necesita / Trabajando / Terminada / En reposo*, con motivo concreto por fila (Aprobación, Respuesta, Falló + causa) y texto de espera real («Creando el worktree», «Iniciando Claude Code»). Paleta de comandos ⌘K sin IA (comandos, tareas, ajustes) donde Tab manda el texto como prompt. ⌘⇧J salta a la siguiente tarea que te necesita, J/K recorre la bandeja y Esc vuelve. Posponer una tarea, que vuelve marcada. Color por estado: verde trabajando, ámbar te necesita, rojo falló y azul terminada sin ver | **Copiar:** bandeja agrupada por estado como pantalla de «Trabajo» (en lugar del estado vacío tipo portada); motivo + texto de espera real en cada fila; ⌘K paleta y ⌘⇧J siguiente que te necesita; J/K en listas; estado «terminada sin ver». **No copiar:** el lienzo infinito con paneles flotantes (las reseñas lo desaconsejan para el FDE) |

## 2. Problemas encontrados (recorrido real, maqueta local, 1440 y ~800 px, claro y oscuro)

Prioridad: **A** rompe o confunde, **B** se ve mal, **C** pulido.

1. **A** Login: «Entrar como FDE» sin estilo (usa `.trab-cta`, que no está cargado en esa pantalla). `LoginFdeEscritorio.svelte:69`
2. **A** El aviso de actualización muestra un error técnico crudo («Cannot read properties of undefined (reading 'invoke')») fuera de Tauri y **tapa la tarjeta de decisión** del chat. `ui/Actualizacion.svelte`
3. **A** Pestaña Fases muestra ese mismo error crudo y dice «No hay objetivos» mientras el panel derecho muestra una fase. Dos fuentes distintas.
4. **A** Pestañas duplicadas: una en la barra de título y otra igual dentro del área («Pagos con tarjeta · necesita»).
5. **A** Dos cajas de texto a la vez en el chat (compositor + «Continuar consulta de agente»). No se sabe dónde escribir.
6. **A** La migaja de la barra de título dice «Proyectos» en Reuniones, Reportes y Biblioteca.
7. **B** Ids internos a la vista: «fase 1 «t1»», «11» en el panel de fases.
8. **B** Navegación repetida: el riel (iconos sin nombre) y el pie del árbol (Reuniones, Reportes, Biblioteca) llevan a lo mismo.
9. **B** Árbol: nombres cortados sin tooltip y barra de desplazamiento horizontal visible.
10. **B** Estado vacío inicial con aspecto de página: título grande, pasos 1-2-3 en un solo párrafo, botón «Añadir proyecto» partido en dos líneas.
11. **B** Panel derecho del Tablero dice «Selecciona una tarea» aunque hay una abierta.
12. **B** Diff: «Enviar al agente» parece deshabilitado sin explicar por qué.
13. **B** El tema elegido por parámetro se invierte en la maqueta (oscuro↔claro); revisar la clave que lee `tema`.
14. **C** Mezcla de alias de tokens viejos (`--bloque`, `--lima`, `--verde` = azul) que confunden; `.btn` con sombra de color tipo web.
15. **C** Reportes (Escucha) y Biblioteca no comparten la barra de herramientas ni el estado de carga del resto.

## 3. Fundamentos (tokens)

La paleta vigente es **C, Grafito y rojo**, mediante los tokens de `src/app.css`
(ver [APARIENCIA-DESKA.md](APARIENCIA-DESKA.md)). Sustituye a Medianoche y a rojo/azul pastel. Cambios:

- **Color por rol, sin alias engañosos.** Quedan: `--bg --riel --lado --centro --panel --campo --hover --sel --linea --linea2 --txt --txt2 --txt3 --pri --pri-t --sobre-pri --atn --ok --rojo` + fondos suaves `--atnf --okf --rojof`. Los alias viejos se migran archivo por archivo y luego se borran.
- **Fondo:** se quitan los degradados radiales del `body` (efecto web). Superficies planas; profundidad solo por `--linea` y un tono.
- **Tipografía:** Bricolage Grotesque para UI, JetBrains Mono solo para datos (ramas, horas, ids que el usuario necesita). Escala fija: 11 (etiqueta) · 12 (secundario) · 13 (base) · 15 (título de vista) · 18 (título de diálogo). Sin tamaños sueltos.
- **Espaciado:** 4 · 8 · 12 · 16 · 24. Alturas: fila 28, control 28, control principal 32, barra de herramientas 40, barra de título 38, barra de estado 24.
- **Radios:** 6 controles, 8 paneles y menús, 10 diálogos. Sombra solo en menús, diálogos y avisos.
- **Movimiento:** 120–180 ms, solo en apertura de menús, paneles y cambio de estado; respeta `prefers-reduced-motion`.
- **Contraste:** AA medido para `--txt3`, `--atn` y `--rojo` sobre `--centro` y `--panel` en ambos temas antes de cerrar la base.

## 4. Componentes base (en `src/lib/ui/`)

| Componente | Uso |
|---|---|
| `Boton` (primario, normal, fantasma, peligro; tamaños 28/32; con icono y atajo) | Reemplaza `.btn`, `.trab-cta`, botones locales |
| `BarraVista` (título, estado, acciones, «volver») | Encabezado único de toda vista |
| `Pildora` de estado (texto + forma + color) | Te necesita · Trabajando · Hecha · Error · En pausa |
| `Fila` de lista (icono, texto con tooltip, detalle, atajo) | Árbol, bandeja, reuniones, reportes |
| `Vacio` (icono, frase, una acción) | Todos los estados vacíos |
| `Cargando` (esqueleto de filas) y `BandaError` (qué pasó + «Reintentar») | Carga y error dentro de la vista |
| `Campo` (texto, contraseña, selección) | Login, formularios, diálogos |
| `Dialogo` y `MenuContextual` | Crear proyecto/tarea, acciones por clic derecho |

## 5. Patrones

- **Navegación:** riel con 4 destinos con nombre al pasar el mouse (Trabajo, Reuniones, Reportes, Biblioteca) + Ajustes abajo. El pie del árbol desaparece. El árbol solo aparece en Trabajo.
- **Pestañas:** una fila, en la barra de título, una por tarea abierta. Dentro de la tarea, subpestañas Chat · Fases · Cambios · Diseño.
- **Una sola caja de texto** por vista. La decisión pendiente va como tarjeta fija arriba del compositor, no flotante.
- **Gasto de cuota:** todo botón que lanza agentes dice qué lanza («Continuar fase 1 · Codex»).
- **Vacío / carga / error:** mismo lugar y mismo componente en todas las vistas; el error dice qué pasó y qué hacer, sin texto técnico (el detalle va en «Ver detalle»).
- **Avisos de actualización:** fuera de Tauri no se muestran; dentro, banda delgada en la barra de estado.
- **Bandeja de trabajo (de Deska):** la vista de inicio agrupa las tareas en Te necesita · Trabajando · Terminada sin ver · En reposo, con una fila por tarea, su motivo y el texto de espera real que dé Fiber. Si un estado no viene de Fiber, no se inventa.
- **Teclado:** ⌘K paleta, ⌘J saltar a tarea, ⌘⇧J siguiente que te necesita, J/K en listas, ⌘N nueva tarea, ⌘1-4 subpestañas, Esc volver, ⌘, ajustes.

## 6. Prioridades por pantalla

1. **Login FDE:** tarjeta compacta tipo ventana de app, botón base, portal público como botón secundario.
2. **Shell:** barra de título única, riel con nombres, árbol sin desborde, barra de estado.
3. **Tarea (chat):** una caja de texto, tarjeta de decisión fija, sin ids crudos.
4. **Fases / Cambios / Tablero:** misma fuente de estado que el panel derecho; vacíos y errores con componente.
5. **Reuniones, Reportes, Biblioteca:** `BarraVista` + `Fila` + `Vacio`.
6. **Aviso de actualización.**
7. **Móvil (`src/movil`):** mismos tokens; aquí sí cabe patrón de app móvil (barra inferior).

## 7. Orden de implementación (commits pequeños)

1. Tokens limpios en `app.css` + quitar fondo degradado (sin cambio visual grande).
2. Componentes base: `Boton`, `Campo`, `Pildora`, `Vacio`, `Cargando`, `BandaError`, `BarraVista`.
3. Login con componentes base (arregla el botón).
4. Aviso de actualización (oculto fuera de Tauri, sin error crudo, sin tapar).
5. Shell: pestañas únicas, migaja correcta, riel con nombres, quitar pie duplicado, árbol sin desborde.
6. Tarea: una caja de texto, tarjeta de decisión, nombres en vez de ids.
7. Fases/Cambios/Tablero: estados unificados.
8. Reuniones, Reportes, Biblioteca.
9. Móvil.
10. Migrar y borrar alias viejos.

Cada paso: `bun test`, `svelte-check`, `bun run lineas`, `vite build` y revisión en el navegador a 1440 y 900 px, claro y oscuro.

## No verificado

- Sesión real de Supabase y Tauri: el recorrido se hizo con `maqueta/prueba-maqueta.html` (datos de ejemplo).
- Contraste de la paleta C medido sobre los tokens reales; ver [paleta-c.md](../noche/paleta-c.md).
- Móvil: no recorrido todavía.

## Estado de la implementación (2026-11-23)

Hecho: pasos 1 a 7 y parte del 8 (Reuniones y Biblioteca); bandeja de trabajo; ⌘1-4 en la tarea; vista de proyecto como lista con notas y pendientes (sin lienzo ni kanban); panel derecho solo con fases.
Después: base visual con capas translúcidas y botones con relieve (sin neón), botones viejos unificados, Reportes con cabecera de app, paleta ⌘K con comandos y recorrido guiado de 9 pasos para la 0.1.5 (`shell/Recorrido.svelte`, se repite desde ⌘K).
Después (2026-11-23, tarde): menú de clic derecho en tareas del árbol y la bandeja (`shell/MenuTarea.svelte`: Abrir, Ver fases, Ver cambios, Fijar/Desfijar; tecla Menú o Mayús+F10, flechas, Esc o clic fuera); Diseño más compacto (sin cabecera propia, estado en la fila del proyecto, explorador oculto bajo 900 px; `DesignMode.svelte` en 939 líneas); filtros y botones de Reportes con `.b` y `.entrada`; a 720 px el contenido ya ocupa todo el ancho (antes quedaba en 52 px) y el riel sigue visible junto al árbol desplegable; `src/movil` usa los tokens nuevos.
Luego: `Escucha.svelte` dividido (759 líneas; `FiltrosReportes`, `BandejaReportes` y `filtrarReportes.ts` con pruebas); textos de Diseño en español; alias viejos de tokens eliminados de `app.css` (todo usa los tokens nuevos).
Pendiente: versión 0.1.5 en `src-tauri/tauri.conf.json` (fuera del alcance del rediseño: no se toca `src-tauri`); probar de punta a punta con Supabase y en la app Tauri (lo visto fue la maqueta).
