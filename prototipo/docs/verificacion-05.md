# Encargo 05 · Actividad en vivo de las fases

## Datos y recorrido

- La tarjeta y la pestaña Actividad leen el mismo paso de Fiber por `actividad_corrida`. Durante una invocación, el agente y el rol provienen de `InvocacionActiva`. El tiempo se cuenta desde su inicio y el aviso de silencio aparece a los 90 segundos desde el último evento o desde el inicio del paso si es más reciente.
- Actividad muestra el paso vivo antes de Pasos registrados. Las pestañas conservan su aspecto segmentado, con foco por flechas y selección con Intro. La entrada de Fases tiene una duración configurada de 150 ms.
- Fiber registra la preparación de la copia de trabajo, la instalación aprobada cuando corresponde y la recolección de evidencia inicial prevista por el plan. Los hitos completados aparecen en Pasos registrados. En el despacho concurrente, el motor vincula el identificador de la corrida a la fase tras crear o retomar la copia. La creación de la copia normalmente se alcanza a ver como hito registrado.
- La barra de estado y Agentes usan la misma invocación para el conteo y la etiqueta «Trabajando». En preparación hay un paso activo sin agente. Cuando falta un paso, la tarjeta lo indica. Los errores del intento provienen del motivo persistido por Fiber. La tarjeta también consulta el diagnóstico guardado si la política reemplazó el motivo, por ejemplo al agotar los intentos.
- Se reutilizó el orbe en estados de trabajo existentes y los tokens de la paleta cobre y azul grisáceo. [Paleta del rediseño](paleta-rediseno.md)

## Lista de la skill

**NC** significa «no se pudo comprobar». Los «sí» corresponden a revisión del código o pruebas automatizadas. El entorno respondió `EPERM` al intentar abrir el puerto local que necesita el puente de UI. Los controles del sistema, la selección con ⌘C, la percepción de movimiento en macOS y los tiempos de navegación quedan sin recorrido en el WebView.

| Punto | Tarjeta | Actividad | Barra de estado | Fuentes | Agentes |
| --- | --- | --- | --- | --- | --- |
| Estructura · sin portada, lema, sombra flotante ni «Ver todos» | Sí | Sí | Sí | Sí | Sí |
| Estructura · abre en trabajo útil | Sí | Sí | Sí | Sí | Sí |
| Estructura · ubicación y selección visibles | Sí | Sí | NC | Sí | Sí |
| Estructura · una acción principal con `--boton-pri` | No | NC | NC | NC | Sí |
| Estructura · propiedades en el inspector | No | No | NC | Sí | Sí |
| Estructura · división por líneas o superficies | No | Sí | Sí | Sí | Sí |
| Estructura · ajustes en su propia ventana | NC | NC | NC | Sí | NC |
| Puntero · flecha en botones, pestañas y filas | Sí | Sí | Sí | Sí | Sí |
| Selección · barras, títulos y controles fuera de selección | Sí | Sí | Sí | Sí | Sí |
| Selección · arrastrar y copiar errores, registros, código y rutas | NC | NC | NC | NC | NC |
| Puntero · sin rebote ni zoom | NC | NC | NC | NC | NC |
| Puntero · arrastre de ventana y semáforos libres | NC | NC | NC | NC | NC |
| Teclado · clic derecho nativo útil | NC | NC | NC | NC | NC |
| Teclado · acciones y atajos en menú nativo | NC | NC | NC | NC | NC |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No | No | NC | NC | NC |
| Teclado · foco visible con teclado | Sí | Sí | Sí | Sí | Sí |
| Sistema · acentos atenuados sin foco | NC | NC | NC | NC | NC |
| Sistema · claro/oscuro, reducir transparencia y movimiento | NC | NC | NC | NC | NC |
| Velocidad · abrir sin spinner ni recarga de pantalla | Sí | Sí | Sí | Sí | Sí |
| Velocidad · navegación ≤150 ms medida | NC | NC | NC | NC | NC |
| Velocidad · espera localizada | Sí | Sí | Sí | Sí | Sí |
| ADE · distinguir decisión, ejecución y VERIFIED | Sí | Sí | Sí | NC | NC |
| ADE · tres estados de agente con datos reales | NC | NC | NC | Sí | Sí |
| ADE · contexto antes de aprobar | Sí | NC | NC | NC | NC |
| ADE · veredicto, criterios, evidencia y acceso al diff | No | No | NC | NC | NC |
| ADE · diff con ruido separado y notas por línea | No | NC | NC | NC | NC |
| ADE · hitos y traza bajo demanda | Sí | Sí | NC | NC | NC |
| ADE · modelo, rama, contexto y causa de bloqueo visibles | No | No | NC | NC | No |
| ADE · caché y gasto nuevo distinguidos | NC | NC | NC | NC | NC |
| Identidad · colores de `app.css` | Sí | Sí | Sí | Sí | Sí |
| Identidad · rojo reservado a estados y acciones pertinentes | Sí | Sí | Sí | Sí | Sí |
| Identidad · animaciones expresivas en su lugar y sin bloquear | Sí | Sí | Sí | Sí | Sí |
| Identidad · texto de 13 px, metadatos de 11–12 px y cifras tabulares | Sí | Sí | Sí | Sí | NC |
| Proyecto · datos reales y vacíos explícitos | Sí | Sí | Sí | Sí | Sí |
| Proyecto · controles funcionales | Sí | Sí | Sí | Sí | Sí |
| Proyecto · español neutro | Sí | Sí | Sí | Sí | Sí |
| Proyecto · roles accesibles y contraste | Sí | Sí | Sí | Sí | Sí |
| Proyecto · hasta 950 líneas y dependencias existentes | Sí | Sí | Sí | Sí | Sí |

La tarjeta conserva los pendientes estructurales identificados en la revisión de escritorio. El contrato sigue repartido entre las pestañas de la fase y el inspector y las tarjetas mantienen los contenedores actuales. [Revisión de escritorio](revision-escritorio.md)

## Pruebas

- `bun test src` pasó 908 pruebas, incluido el inventario de movimiento.
- `bun run check` terminó con 0 errores y 0 avisos. `bun scripts/lineas.ts` confirmó un máximo de 939 líneas y `bun scripts/contraste.ts` aprobó los 98 pares.
- `cargo test --lib actividad_` en `fiber-rs` pasó las 8 pruebas seleccionadas, incluida la lectura de una invocación activa antes de que el agente escriba.
- `cargo test --lib` en `fiber-rs` dio 489 aprobadas, 8 ignoradas y 16 fallos asociados a permisos de loopback y `sandbox-exec`. `cargo check` en `src-tauri` compiló con dos avisos preexistentes en `fiber-rs/src/api.rs` y `src-tauri/src/objetivos/despacho.rs`.
