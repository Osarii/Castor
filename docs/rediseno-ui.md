# Rediseño de navegación de Castor

## Modelo

Entra → se convierte en proyecto → se construye por fases → se entrega. La barra izquierda es la única navegación principal. Los proyectos conservan la agrupación por equipo y muestran su estado. La página de cada proyecto tiene Resumen, Chat, Fases, Lienzo y Diseño.

## Mapa antiguo → nuevo

| Antes | Ahora |
| --- | --- |
| Panel | Hoy: decisiones, avisos y reuniones reales |
| Reuniones y Transcripciones | Entradas → Reuniones; la transcripción se abre dentro de la reunión |
| Escucha y botón «Reportar bugs» | Entradas → Reportes |
| Barra de Proyectos y Lienzo general | Proyectos; lista agrupada y vista alternativa de lienzo |
| ListaChats y VistaChat | Proyecto → Chat |
| Trabajos, DetalleTrabajo y TrabajoPersistente | Proyecto → Fases; el detalle del trabajo se muestra si aún no hay objetivo del Chat |
| VistaProyecto y TrazaAgente | Proyecto → Lienzo; la traza del trabajo también aparece en Fases |
| Design Mode | Proyecto → Diseño |
| Castor | Biblioteca → Casos parecidos |
| Cajón DEVSEC | Eliminado |

## Decisiones

- La ruta vive en `nav.seccion`, `nav.proyecto` y `nav.pestana`; `nav.pantalla` solo mantiene compatibilidad con el código antiguo de Diseño. Esc vuelve del proyecto a la lista y después a Hoy.
- Se conservó el contrato real de Chat: «Enviar al orquestador» crea el objetivo pausado. «Continuar» desde el Chat lleva a Fases; la autorización y el aviso de gasto de cuota siguen en el componente de objetivos.
- La lista de objetivos de Rust no incluye `proyecto_id`. Fases muestra únicamente el ID del objetivo que guardó el Chat del proyecto. Si no existe, muestra el detalle del trabajo vinculado, incluido su lanzamiento. No se mezclan objetivos de otros proyectos.
- Los trabajos de reportes sin proyecto vinculado aparecen al final de Proyectos. «Crear proyecto de este trabajo» crea el proyecto real, guarda el enlace y abre Fases. Si el enlace falla, la vista informa el error y el proyecto creado permanece disponible para recuperarlo.
- Si un proyecto y un único trabajo tienen el mismo título, se guarda automáticamente el vínculo existente. Si hay varios títulos iguales, se conserva la selección manual en Lienzo.
- La pantalla Hoy usa trabajos, avisos y reuniones del estado real. No agrega datos de demostración.
- La jerarquía visual mantiene Bricolage Grotesque, JetBrains Mono, crema, verde oscuro y lima. El menú móvil usa el mismo panel lateral; el deslizamiento se suprime con movimiento reducido.

## Sin verificar

- La copia no tiene `node_modules`. `bun install --frozen-lockfile` falló por DNS y la caché de Bun fuera de la carpeta no admite escritura. Por esto no se pudo completar `svelte-check`, la suite completa ni el build.
- La app exige login Supabase. No se inspeccionó visualmente una sesión real ni se tomaron capturas.
- No se ejecutó misión ni «Continuar» con agentes reales; ambas acciones consumen cuota.
- La carpeta Git del worktree está fuera del espacio escribible; `git add` falló al crear `index.lock`. Los cambios quedaron sin commits y no se hizo push.

## Capturas para revisar con sesión FDE

1. Hoy con decisiones y sin decisiones, en claro y oscuro.
2. Barra de Proyectos con equipos en línea y desconectados, estados de trabajo, y menú a 720 px y 320 px.
3. Entradas → Reuniones con transcripción abierta y Entradas → Reportes.
4. Proyecto → Resumen, Chat con plan de seis fases y Fases antes y después de «Enviar al orquestador».
5. Diálogo «Continuar» y traza en vivo, solo con autorización de gasto.
6. Proyecto → Lienzo y Diseño; navegación por teclado, Esc y búsqueda ⌘K.

## Autoevaluación de diseño

La nueva barra hace visible la secuencia de trabajo y elimina los accesos con nombres engañosos. Queda por comprobar en pantalla si el contenido heredado de Fases y Diseño encaja dentro de la página del proyecto, especialmente a 320 px y con texto ampliado. Esa evaluación visual no puede sustituirse con la revisión del código.

## Ronda 2: detalle de fases

- La pestaña Fases muestra una línea de tiempo de las tareas del objetivo vinculado. Cada botón abre el criterio, agentes asignados y corridas cuyo `run_id` aparece en `mision` o `historial_misiones` de esa tarea. De los `receipts` de Fiber se leen invocaciones y duración; de la evidencia se leen `audit_verdict` y `changed_files`. Sin corrida vinculada, el panel lo indica.
- Se corrigieron los errores de tipo de Chat y Reuniones y el diálogo de búsqueda de la barra: cierre con botón, foco programático y entrada accesible por teclado.
- Design Mode ya guarda capturas con `design_mode` → `capture_save` y pares en operaciones mediante `operation_begin` (`before_capture_id`) y `operation_capture_after`. Esas operaciones no tienen `tarea_id`, `mision` ni `run_id`; la evidencia Fiber tampoco incluye identificadores de capturas. Por eso Fases no puede atribuir con seguridad una foto a una tarea y muestra un estado vacío. Para habilitar Antes/Después, el contrato de evidencia de fase necesita `before_capture_id` y `after_capture_id` (o `operation_id` vinculado a `run_id`); entonces se pueden leer las capturas con `design_mode` → `captures` y presentar `CaptureView` sin inventarlas. La captura automática al inicio y fin de cada fase exigiría que el proceso de ejecución dispare `capture_save` o un comando equivalente en ambos momentos; no se cambió Rust en esta ronda.
- `corridas_fiber` solo devuelve `changed_files`, no un diff de líneas por `run_id`. El comando `design_mode` → `operation_diff` corresponde a operaciones de Diseño, sin vínculo con la fase. Para mostrar un diff real de fase falta exponer el diff o conteos `added_lines`/`removed_lines` por misión en la evidencia o en un comando de lectura. La UI declara la limitación junto a la lista real de archivos.
- Verificación de código: `bun test` 184 pruebas correctas; `svelte-check` 560 archivos, 0 errores y 0 avisos; `bun run lineas` 189 archivos, máximo 949 líneas; `bun --bun vite build` correcto.
- Sigue sin verificarse visualmente con login Supabase, a 720/320 px ni con una misión real. Ninguna acción de esta ronda ejecuta agentes ni consume cuota.

## Ronda 3: evidencia antes y después

- Cada resultado nuevo de una misión persistente registra `file_diffs`: ruta, líneas añadidas y quitadas, parche limitado a 32 KiB por archivo y `truncated`. El cálculo compara el repositorio de la misión con su `base_commit`; los resultados anteriores se leen con la lista vacía.
- `before_capture_id` y `after_capture_id` son referencias opcionales a capturas reales del almacén de Diseño. No se guardan imágenes en el JSON de Fiber. La captura automática queda pendiente: Fiber no dispone de una sesión visible de Lodge al inicio y cierre de cada tarea.
- Fases lee el resultado de cada corrida persistente con `fase_evidencia`. Muestra las capturas en dos columnas, apiladas hasta 720 px, y el parche por archivo en secciones desplegables. Permite adjuntar una captura existente de Diseño; sin capturas ofrece abrir Diseño para tomar una. Una fase sin interfaz visible puede carecer de capturas, pero conserva el diff.
- No se ejecutó una misión real ni se comprobó la vista con una sesión Supabase autenticada.
